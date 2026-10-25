Superseded by notes/ZeroCopy.md and tracked in GitHub issues (#17):
 item 1 → #9, item 2 → #9, item 3 → already done (Term.values is a Vec),
 item 4 → #16, item 5 → #12. Paths below refer to an older layout (src/main.rs).

 Performance Optimization Plan for src/main.rs

 Context

 rump implements a boolean conjunction inverted index — an index that, given an assignment of
 key-value pairs, retrieves all stored conjunctions that the assignment satisfies. The core data
 path is:

 - Insert: build a HashMap<usize, HashMap<Rc<KeyValue>, Rc<PostingList>>> keyed by conjunction size
 - Lookup: for each kv in the assignment, look up its posting list, collect MatchLines

 The current code is correct and already avoids the large Vec-clone that existed earlier. The
 remaining opportunities are in allocations, hash performance, and container choice.

 ---
 Optimizations (prioritized)

 1. Replace default HashMap hasher with ahash — High impact, easy

 Rust's default SipHash is DoS-resistant but ~2–3× slower than alternatives for trusted input.
 ahash (or rustc-hash) is the standard choice in performance-sensitive Rust.

 # Cargo.toml
 [dependencies]
 ahash = "0.8"

 use ahash::HashMap;  // drop-in replacement

 Affects every HashMap operation: PostingPostingPostingEntry(), get(), or_default().

 ---
 2. Use Box<str> instead of String in Value::String — Medium impact

 String is 24 bytes (ptr + len + capacity). Box<str> is 16 bytes (ptr + len) — no unused capacity,
 and it signals immutability. Since Value is never mutated after construction, the capacity field
 is wasted.

 enum Value {
     String(Box<str>),
     Integer(i64),
 }

 Term::new already converts via into_iter().collect(), so construction sites change minimally:
 Value::String("NY".into())  // &str → Box<str> via Into

 ---
 3. Replace HashSet<Value> with Vec<Value> in Term — Medium impact

 HashSet allocates a hash table even for 1–2 elements (the common case in this domain). For small
 sets, a Vec with linear search is faster and cheaper.

 struct Term {
     key: String,
     op: Operator,
     values: Vec<Value>,
 }

 Term::new simplifies: values is already a Vec<Value> from the caller — no .into_iter().collect()

     Term::new simplifies: values is already a Vec<Value> from the caller — no
     .into_iter().collect() needed at all. Dedup isn't needed since callers shouldn't pass
     duplicates, but can be added with values.dedup() after sorting if required.

     This also removes the Hash bound requirement on Value (can drop Hash from Value's derives if
     HashSet is removed — simplifies the type).

     ---
     4. Avoid redundant Rc<KeyValue> allocation in insert — Low-medium impact

     Currently, Rc::new(KeyValue { ... }) always allocates even when the posting list PostingPostingPostingEntry already
     exists. There is no stable way to avoid this with the PostingPostingPostingEntry() API without the nightly raw_PostingPostingPostingEntry
      API. The pragmatic fix is to check for existence first:

     // Borrow<KeyValue> is implemented for Rc<KeyValue>, so get() accepts &KeyValue
     let kv_ref = KeyValue { key: key.clone(), value: value.clone() };
     let postings = if let Some(p) = posting_list.get(&kv_ref) {
         p
     } else {
         posting_list.PostingPostingPostingEntry(Rc::new(kv_ref)).or_default()
     };
     Rc::get_mut(postings).unwrap().push(PostingPostingPostingEntry { conj_id: idx, op: op.clone() });

     This avoids the Rc allocation on the hot path (existing keys), at the cost of two lookups on
     new keys — a good trade when most values repeat across conjunctions.

     ---
     5. Freeze posting lists to Box<[PostingPostingPostingEntry]> after build — Low impact, correctness signal

     After all insert calls complete, posting lists never grow. Converting Vec<PostingPostingPostingEntry> → Box<[PostingPostingPostingEntry]>
      releases excess capacity and makes the immutability explicit.

     This requires a freeze(&mut self) method called after all insertions:

     fn freeze(&mut self) {
         // Convert Rc<Vec<PostingPostingPostingEntry>> → Rc<[PostingPostingPostingEntry]> — requires changing PostingList type
     }

     This changes the PostingList type alias and MatchLine.postings type, so it's the most invasive
     change. Worth doing, but should be done last.

     ---
     Files to modify

     - src/main.rs — all changes
     - Cargo.toml — add ahash dependency

