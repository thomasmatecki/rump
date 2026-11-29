"""LLDB summaries for the index's packed types, in the docs' notation.

A `PostingEntry` shows as `4`, or `¬4` when negated, and `END` for the
exhausted marker, instead of the raw `u32` it packs (id << 1 | !negated).
`SortKey`, `Cursor` and `Slot` build on that, e.g. a cursor shows as
`¬4 at 1/3`, its current entry and position. A query's `KeyGroups` expands
straight to its key-values, each shown as its key, ordinal and the length
of its list in each bucket, e.g. `FieldId(3) #0 lists [0, 2, 1]`.

Loaded by `lldb.launch.initCommands` in `.vscode/settings.json`. By hand:
`command script import .vscode/lldb/rump_formatters.py`.
"""

import lldb

END = 0xFFFFFFFF
CATEGORY = "rump"
PREFIX = "rump::core::index::"


def entry_str(raw):
    if raw == END:
        return "END"
    conj_id = raw >> 1
    return f"¬{conj_id}" if raw & 1 == 0 else str(conj_id)


def raw_field(valobj, depth=1):
    """The `u32` inside `depth` levels of single-field tuple structs."""
    v = valobj.GetNonSyntheticValue()
    for _ in range(depth):
        v = v.GetChildAtIndex(0).GetNonSyntheticValue()
    return v.GetValueAsUnsigned()


def posting_entry(valobj, _dict):
    return entry_str(raw_field(valobj, 1))


def sort_key(valobj, _dict):
    return entry_str(raw_field(valobj, 2))


def cursor(valobj, _dict):
    v = valobj.GetNonSyntheticValue()
    pos = v.GetChildMemberWithName("pos").GetValueAsUnsigned()
    postings = v.GetChildMemberWithName("postings").GetNonSyntheticValue()
    length = postings.GetChildMemberWithName("length").GetValueAsUnsigned()
    if pos >= length:
        return f"END at {pos}/{length}"
    ptr = postings.GetChildMemberWithName("data_ptr").GetValueAsUnsigned()
    err = lldb.SBError()
    raw = valobj.GetProcess().ReadUnsignedFromMemory(ptr + 4 * pos, 4, err)
    if err.Fail():
        return f"? at {pos}/{length}"
    return f"{entry_str(raw)} at {pos}/{length}"


def slot(valobj, _dict):
    v = valobj.GetNonSyntheticValue()
    key = entry_str(raw_field(v.GetChildMemberWithName("key"), 2))
    start = v.GetChildMemberWithName("start").GetValueAsUnsigned()
    end = v.GetChildMemberWithName("end").GetValueAsUnsigned()
    return f"{key} cursors {start}..{end}"


def field_id(valobj, _dict):
    return f"FieldId({raw_field(valobj, 1)})"


def key_str(key_ref):
    """A `&K` as its pointee's summary, or its value for a plain integer."""
    key = key_ref.Dereference()
    return key.GetSummary() or key.GetValue() or key.GetTypeName()


def keyed_postings(valobj, _dict):
    v = valobj.GetNonSyntheticValue()
    key = key_str(v.GetChildMemberWithName("key"))
    ordinal = v.GetChildMemberWithName("ordinal").GetValueAsUnsigned()
    # rustc's providers give the slice its elements as children, and each
    # Vec its length as its number of children.
    buckets = v.GetChildMemberWithName("buckets")
    buckets.SetPreferSyntheticValue(True)
    lens = [buckets.GetChildAtIndex(i).GetNumChildren() for i in range(buckets.GetNumChildren())]
    return f"{key} #{ordinal} lists {lens}"


class KeyGroupsProvider:
    """`KeyGroups(Vec<KeyedPostings>)` shown as the Vec's elements, without
    the tuple struct's `__0` level in between."""

    def __init__(self, valobj, _dict):
        self.valobj = valobj
        self.update()

    def update(self):
        self.vec = self.valobj.GetNonSyntheticValue().GetChildAtIndex(0)
        self.vec.SetPreferSyntheticValue(True)
        return False

    def num_children(self):
        return self.vec.GetNumChildren()

    def get_child_index(self, name):
        try:
            return int(name.lstrip("[").rstrip("]"))
        except ValueError:
            return -1

    def get_child_at_index(self, index):
        return self.vec.GetChildAtIndex(index)

    def has_children(self):
        return True


def key_groups(valobj, _dict):
    vec = valobj.GetNonSyntheticValue().GetChildAtIndex(0)
    vec.SetPreferSyntheticValue(True)
    pairs = vec.GetNumChildren()
    # As `KeyGroups::iter` chunks them: by key and ordinal, adjacent.
    groups, last = 0, None
    for i in range(pairs):
        p = vec.GetChildAtIndex(i).GetNonSyntheticValue()
        group = (
            key_str(p.GetChildMemberWithName("key")),
            p.GetChildMemberWithName("ordinal").GetValueAsUnsigned(),
        )
        if group != last:
            groups, last = groups + 1, group
    return f"{pairs} key-values in {groups} groups"


def __lldb_init_module(debugger, _dict):
    # name: (function, whether its children still expand under it)
    summaries = {
        "posting::PostingEntry": ("posting_entry", False),
        "match_list::SortKey": ("sort_key", False),
        "match_list::Cursor": ("cursor", False),
        "match_list::Slot": ("slot", False),
        "groups::KeyedPostings": ("keyed_postings", True),
        "groups::KeyGroups": ("key_groups", True),
    }
    for name, (fn, expand) in summaries.items():
        regex = "^" + (PREFIX + name).replace(":", "\\:") + "(<.*>)?$"
        e = " -e" if expand else ""
        debugger.HandleCommand(
            f"type summary add -w {CATEGORY}{e} -x '{regex}' -F {__name__}.{fn}"
        )
    debugger.HandleCommand(
        f"type summary add -w {CATEGORY} -x '^rump\\:\\:core\\:\\:schema\\:\\:FieldId$' -F {__name__}.field_id"
    )
    regex = "^" + (PREFIX + "groups::KeyGroups").replace(":", "\\:") + "(<.*>)?$"
    debugger.HandleCommand(
        f"type synthetic add -w {CATEGORY} -x '{regex}' -l {__name__}.KeyGroupsProvider"
    )
    # rustc's Rust category has a catch-all synthetic provider but no
    # catch-all summary, so these apply whichever category loads first.
    # The summaries read the raw fields (GetNonSyntheticValue) for that reason.
    debugger.HandleCommand(f"type category enable {CATEGORY}")
