"""Writes an OpenRTB-shaped load for `rump-client` to stdout: INSERTs of
campaign targeting expressions, then MATCHes of bid requests.

    uv run scripts/gen-openrtb.py > target/openrtb.rump
    ./target/release/rump-client < target/openrtb.rump

Options: --exprs (100), --matches (1000), --seed (8), --seeded (0.3). Seeded,
so every run with the same options writes the same commands. Stats on the
expressions go to stderr. `uv run` installs Faker, from pyproject.toml.

Requests are shaped like github.com/openrtb/examples (Brandscreen, Rubicon
Project, SpotX): web and app, banner and video, some with several
impressions. A request becomes one MATCH per impression, carrying the
request's fields and that impression's. Nested objects become dotted names
(`device.geo.country`), arrays become repeated keys (`site.cat='IAB1'
site.cat='IAB15'`), and the floats rump has no type for become integers:
`imp.bidfloor` in cents. `user.yob`, a string in some examples, is an
integer, and so are `app.id` and `app.publisher.id`, as in
test-data/impr-req.txt. Every field has one type throughout, since a
space's schema fixes each field's type on first use.

Expressions are shaped like test-data/impr-req.txt, and larger: an AND of
five groups (format, geo, device, inventory, audience) and two to four
more (floor and auction, brand safety, compliance, language or carrier),
nesting ORs up to three deep, with NOT, NOT IN, BETWEEN and comparisons.
Their DNFs stay under --max-conjunctions (500), well inside the server's
limit (10,000).

A --seeded share of the expressions is built around a request so that it
matches it, and those requests' impressions are among the MATCHes, so some
MATCHes find something. The rest of both are drawn independently from the
same skewed populations.
"""

import argparse
import math
import random
import sys

from faker import Faker

# --- Populations ----------------------------------------------------------

BANNER_SIZES = [(300, 250), (728, 90), (320, 50), (160, 600), (300, 600),
                (970, 250), (320, 480), (468, 60)]
VIDEO_SIZES = [(640, 480), (1280, 720), (1920, 1080), (400, 300)]
VIDEO_MIMES = ["video/mp4", "video/webm", "video/x-flv",
               "application/javascript", "application/x-shockwave-flash"]
COUNTRIES = ["USA", "CAN", "GBR", "DEU", "FRA", "AUS", "BRA", "MEX", "JPN",
             "IND"]
REGIONS = {
    "USA": ["CA", "NY", "TX", "FL", "IL", "PA", "OH", "GA", "NC", "MI", "NJ",
            "VA", "WA", "AZ", "MA", "MD", "DC", "CO", "OR", "NV"],
    "CAN": ["ON", "QC", "BC", "AB", "MB", "NS"],
    "GBR": ["ENG", "SCT", "WLS", "NIR"],
    "DEU": ["BY", "BE", "HH", "NW", "HE"],
    "FRA": ["IDF", "ARA", "PAC", "OCC"],
    "AUS": ["NSW", "VIC", "QLD", "WA"],
    "BRA": ["SP", "RJ", "MG"],
    "MEX": ["CMX", "JAL", "NLE"],
    "JPN": ["13", "27", "23"],
    "IND": ["MH", "DL", "KA"],
}
# os: (weight, [(make, [models])], [osv], devicetypes for an app)
DEVICES = {
    "iOS": ([("Apple", ["iPhone", "iPad"])], ["15.8", "16.7", "17.5", "18.1"],
            [1, 4, 5]),
    "Android": ([("Samsung", ["SCH-I535", "SM-G991U", "SM-S918B"]),
                 ("Google", ["Pixel 7", "Pixel 8"]),
                 ("Motorola", ["moto g"])],
                ["11", "12", "13", "14"], [1, 4, 5]),
    "Windows": ([("Microsoft", ["PC"])], ["10", "11"], [2]),
    "macOS": ([("Apple", ["Mac"])], ["13", "14", "15"], [2]),
}
OS_WEIGHTS = {"iOS": 4, "Android": 5, "Windows": 3, "macOS": 1}
CARRIERS = ["Verizon Wireless", "AT&T", "T-Mobile", "310-410", "Vodafone",
            "Rogers", "Orange", "Telstra", "WIFI"]
LANGUAGES = ["en", "es", "fr", "de", "pt", "ja", "hi"]
# IAB content categories, top-level and a few subcategories each.
IAB = [f"IAB{n}" for n in range(1, 27)] + [
    f"IAB{n}-{m}" for n in range(1, 27) for m in (1, 2, 5, 10)]


def zipf(pool, s=1.1):
    """`pool` with Zipf weights, its first items the most likely."""
    weights = [1 / (i + 1) ** s for i in range(len(pool))]
    total = 0.0
    cum = []
    for w in weights:
        total += w
        cum.append(total)
    return pool, cum


class World:
    """The skewed populations requests and expressions both draw from."""

    def __init__(self, r: random.Random, fake: Faker):
        self.r = r
        self.domains = zipf(sorted({fake.domain_name() for _ in range(400)}))
        self.adomains = zipf(sorted({fake.domain_name() for _ in range(120)}))
        self.cities = {
            (c, reg): sorted({fake.city() for _ in range(6)})
            for c, regs in REGIONS.items() for reg in regs
        }
        self.segments = zipf([f"seg_{n}" for n in
                              r.sample(range(10_000, 99_999), 500)], 0.9)
        self.deals = zipf([f"{r.getrandbits(20):05x}.{r.getrandbits(20):05x}."
                           f"{r.getrandbits(16):04x}" for _ in range(60)])
        self.iab = zipf(IAB, 0.8)
        self.sites = zipf([{
            "site.id": str(r.randint(1_000, 99_999)),
            "site.domain": d,
            "site.cat": self.pick_n(self.iab, 1, 3),
            "site.publisher.id": fake.bothify("pub-####"),
        } for d in r.sample(self.domains[0], 250)])
        self.apps = zipf([{
            "app.id": r.randint(10_000, 99_999),
            "app.bundle": f"com.{fake.word()}.{fake.word()}",
            "app.domain": f"http://{fake.domain_name()}",
            "app.cat": self.pick_n(self.iab, 1, 3),
            "app.privacypolicy": r.choice([0, 1, 1, 1]),
            "app.publisher.id": r.randint(1_000, 9_999),
        } for _ in range(200)])
        self.countries = zipf(COUNTRIES, 1.6)

    def pick(self, pool):
        items, cum = pool
        return self.r.choices(items, cum_weights=cum)[0]

    def pick_n(self, pool, lo, hi):
        """`lo` to `hi` distinct items of `pool`, sorted."""
        n = self.r.randint(lo, hi)
        out = set()
        for _ in range(n * 4):
            out.add(self.pick(pool))
            if len(out) == n:
                break
        return sorted(out)


# --- Requests -------------------------------------------------------------

def request(w: World):
    """One bid request: its shared fields, and one field list per
    impression. Each a list of (key, value), a key repeating for an
    array."""
    r = w.r
    f = []
    f += [("at", r.choice([1, 2, 2, 2])), ("tmax", r.choice(range(80, 501, 10)))]

    app = r.random() < 0.55
    os_ = r.choices(list(OS_WEIGHTS), weights=list(OS_WEIGHTS.values()))[0]
    if app and os_ in ("Windows", "macOS"):
        os_ = r.choice(["iOS", "Android"])
    makes, osvs, app_types = DEVICES[os_]
    make, models = r.choice(makes)
    devicetype = r.choice(app_types) if app else (2 if os_ in ("Windows", "macOS") else r.choice([1, 4]))
    country = w.pick(w.countries)
    region = r.choice(REGIONS[country])
    f += [
        ("device.os", os_), ("device.osv", r.choice(osvs)),
        ("device.make", make), ("device.model", r.choice(models)),
        ("device.devicetype", devicetype),
        ("device.connectiontype", r.choice([0, 1, 2, 3, 4, 5, 6])),
        ("device.js", r.choice([0, 1, 1, 1])),
        ("device.dnt", r.choice([0, 0, 0, 1])),
        ("device.language", r.choice(LANGUAGES)),
        ("device.geo.country", country), ("device.geo.region", region),
        ("device.geo.city", r.choice(w.cities[(country, region)])),
        ("device.geo.metro", str(r.randint(500, 881))),
        ("device.geo.zip", f"{r.randint(1_000, 99_999):05d}"),
        ("device.geo.type", r.choice([1, 2, 3])),
    ]
    if devicetype != 2:
        f.append(("device.carrier", r.choice(CARRIERS)))
    if app:
        f += flat(w.pick(w.apps))
    else:
        f += flat(w.pick(w.sites))

    f += [("user.id", f"{r.getrandbits(80):020x}")]
    if r.random() < 0.7:
        f += [("user.yob", r.randint(1950, 2008))]
    if r.random() < 0.6:
        f += [("user.gender", r.choice(["M", "F", "O"]))]
    f += [("user.data.segment.id", s) for s in w.pick_n(w.segments, 2, 12)]
    f += [("bcat", c) for c in w.pick_n(w.iab, 0, 5)]
    f += [("badv", d) for d in w.pick_n(w.adomains, 0, 3)]
    f += [("regs.coppa", r.choice([0] * 9 + [1]))]

    video = r.random() < 0.35
    n_imp = r.choices([1, 2, 3], weights=[7, 2, 1])[0]
    imps = [impression(w, video, i, n_imp) for i in range(n_imp)]
    return f, imps


def impression(w: World, video: bool, i: int, n: int):
    r = w.r
    f = [("imp.id", str(i + 1)),
         ("imp.bidfloor", int(r.lognormvariate(math.log(80), 0.9))),
         ("imp.instl", r.choice([0] * 9 + [1]))]
    if r.random() < 0.25:
        f += [("imp.pmp.private_auction", r.choice([0, 1]))]
        f += [("imp.pmp.deals.id", d) for d in w.pick_n(w.deals, 1, 2)]
    if video:
        vw, vh = r.choice(VIDEO_SIZES)
        mn = r.choice([0, 5, 6, 15])
        # Pre-, mid- and post-roll, as in SpotX's multiple-impression example.
        startdelay = [0, 300, -2][i] if n == 3 else r.choice([0, 0, -1, -2, 300])
        f += [("imp.video.w", vw), ("imp.video.h", vh),
              ("imp.video.minduration", mn),
              ("imp.video.maxduration", r.choice([15, 30, 60, 120])),
              ("imp.video.linearity", r.choice([1, 1, 1, 2])),
              ("imp.video.startdelay", startdelay),
              ("imp.video.pos", r.choice([0, 1, 3])),
              ("imp.video.boxingallowed", r.random() < 0.7),
              ("imp.video.sequence", i + 1)]
        f += [("imp.video.mimes", m) for m in sorted(r.sample(VIDEO_MIMES, r.randint(1, 4)))]
        f += [("imp.video.protocol", p) for p in sorted(r.sample([1, 2, 3, 5, 6], r.randint(1, 3)))]
        f += [("imp.video.api", a) for a in sorted(r.sample([1, 2, 3, 5], r.randint(0, 2)))]
        f += [("imp.video.battr", b) for b in sorted(r.sample(range(1, 18), r.randint(0, 3)))]
        f += [("imp.video.playbackmethod", p) for p in sorted(r.sample([1, 2, 3, 5], r.randint(1, 2)))]
    else:
        bw, bh = r.choices(BANNER_SIZES, weights=[8, 5, 4, 2, 2, 1, 1, 1])[0]
        f += [("imp.banner.w", bw), ("imp.banner.h", bh),
              ("imp.banner.pos", r.choice([0, 1, 1, 3, 4, 7]))]
        f += [("imp.banner.battr", b) for b in sorted(r.sample(range(1, 18), r.randint(0, 6)))]
        f += [("imp.banner.btype", b) for b in sorted(r.sample([1, 2, 3, 4], r.randint(0, 2)))]
        f += [("imp.banner.api", a) for a in sorted(r.sample([1, 2, 3, 5], r.randint(0, 2)))]
    return f


def flat(obj):
    out = []
    for k, v in obj.items():
        out += [(k, x) for x in v] if isinstance(v, list) else [(k, v)]
    return out


# --- Expressions ----------------------------------------------------------
#
# A node is ("term", text, test) | ("and", [node]) | ("or", [node]) |
# ("not", node), where `test` says whether a request's fields (a dict of
# value lists) satisfy the term, as rump decides it: a term on a field the
# request doesn't have is false, and its negation true.

def lit(v):
    if isinstance(v, bool):
        return "TRUE" if v else "FALSE"
    if isinstance(v, int):
        return str(v)
    # The lexer takes '…' or "…", with no escapes.
    return f'"{v}"' if "'" in v else f"'{v}'"


def term(text, test):
    return ("term", text, test)


def eq(k, v):
    return term(f"{k}={lit(v)}", lambda f: v in f.get(k, ()))


def cmp(k, op, n):
    tests = {"<": int.__lt__, "<=": int.__le__, ">": int.__gt__, ">=": int.__ge__}
    return term(f"{k} {op} {n}", lambda f: any(tests[op](x, n) for x in f.get(k, ())))


def between(k, lo, hi):
    return term(f"{k} BETWEEN {lo} AND {hi}", lambda f: any(lo <= x <= hi for x in f.get(k, ())))


def flag(k):
    """`k`, a boolean field, true."""
    return term(k, lambda f: True in f.get(k, ()))


def is_in(k, vs, negated=False):
    vs = sorted(set(vs), key=lambda v: (str(type(v)), v))
    if len(vs) == 1 and not negated:
        return eq(k, vs[0])
    text = f"{k} {'NOT IN' if negated else 'IN'} {{{', '.join(map(lit, vs))}}}"
    return term(text, lambda f: any(x in vs for x in f.get(k, ())) != negated)


def and_(*ns):
    ns = [n for n in ns if n is not None]
    return ns[0] if len(ns) == 1 else ("and", ns)


def or_(*ns):
    ns = [n for n in ns if n is not None]
    return ns[0] if len(ns) == 1 else ("or", ns)


def not_(n):
    return ("not", n)


def dnf(n, negated=False):
    """How many conjunctions `n`, or its negation, has in DNF, before any
    merging: AND multiplies, OR adds, NOT swaps them."""
    kind = n[0]
    if kind == "term":
        return 1
    if kind == "not":
        return dnf(n[1], not negated)
    sizes = [dnf(c, negated) for c in n[1]]
    if (kind == "and") != negated:
        return math.prod(sizes)
    return sum(sizes)


def holds(n, fields):
    """Whether `fields` satisfy `n`."""
    kind = n[0]
    if kind == "term":
        return n[2](fields)
    if kind == "not":
        return not holds(n[1], fields)
    return (all if kind == "and" else any)(holds(c, fields) for c in n[1])


def depth(n):
    return 0 if n[0] == "term" else 1 + (depth(n[1]) if n[0] == "not" else max(map(depth, n[1])))


def render(n, top=True):
    kind = n[0]
    if kind == "term":
        return n[1]
    if kind == "not":
        return f"NOT {render(n[1], False)}"
    sep = " AND " if kind == "and" else " OR "
    s = sep.join(render(c, False) for c in n[1])
    return s if top else f"({s})"


class Campaign:
    """Builds one targeting expression. With `seed`, a request's fields
    (shared and one impression's, as a dict of value lists), every group
    is built so that the request satisfies it."""

    def __init__(self, w: World, seed=None):
        self.w, self.r = w, w.r
        self.seed = seed

    def has(self, k):
        return self.seed is not None and k in self.seed

    def val(self, k):
        return self.seed[k][0]

    def vals(self, k, pool, lo, hi):
        """`lo` to `hi` values from `pool`, with one of the seed's if it
        has `k`."""
        out = set(self.r.sample(pool, min(len(pool), self.r.randint(lo, hi))))
        if self.has(k):
            out.add(self.r.choice(self.seed[k]))
        return sorted(out)

    def avoid(self, k, pool, lo, hi):
        """`lo` to `hi` values from `pool`, none of them the seed's."""
        taken = set(self.seed.get(k, [])) if self.seed else set()
        rest = [v for v in pool if v not in taken]
        return sorted(self.r.sample(rest, min(len(rest), self.r.randint(lo, hi))))

    def maybe(self, p, node):
        return node if self.r.random() < p else None

    # The five groups every expression has.

    def format(self):
        r = self.r
        video = self.has("imp.video.w") or (self.seed is None and r.random() < 0.35)
        if video:
            lo = self.val("imp.video.maxduration") if self.has("imp.video.maxduration") else 30
            return and_(
                cmp("imp.video.maxduration", ">=", min(lo, r.choice([15, 30]))),
                is_in("imp.video.mimes", self.vals("imp.video.mimes", VIDEO_MIMES, 1, 2)),
                is_in("imp.video.protocol", self.vals("imp.video.protocol", [2, 3, 5, 6], 1, 3)),
                or_(cmp("imp.video.startdelay", ">", 0),
                    is_in("imp.video.startdelay", self.vals("imp.video.startdelay", [0, -1, -2], 1, 2))),
                self.maybe(0.5, flag("imp.video.boxingallowed")
                           if not self.has("imp.video.boxingallowed") or self.val("imp.video.boxingallowed")
                           else not_(flag("imp.video.boxingallowed"))),
                self.maybe(0.4, between("imp.video.w", 400, r.choice([1280, 1920]))
                           if not self.has("imp.video.w") or 400 <= self.val("imp.video.w") <= 1280 else None),
            )
        sizes = r.sample(BANNER_SIZES, r.randint(1, 3))
        if self.has("imp.banner.w"):
            own = (self.val("imp.banner.w"), self.val("imp.banner.h"))
            sizes = [own] + [s for s in sizes if s != own][:2]
        return and_(
            or_(*(and_(eq("imp.banner.w", bw), eq("imp.banner.h", bh)) for bw, bh in sizes)),
            self.maybe(0.6, is_in("imp.banner.pos", self.vals("imp.banner.pos", [0, 1, 3, 4, 7], 1, 3))),
            self.maybe(0.4, is_in("imp.banner.battr", self.avoid("imp.banner.battr", range(1, 18), 1, 3), True)),
        )

    def geo(self):
        r = self.r
        countries = self.vals("device.geo.country", COUNTRIES[:5], 1, 3)
        own = self.val("device.geo.country") if self.has("device.geo.country") else None
        branches = []
        for c in countries:
            if r.random() < 0.6:
                regions = self.vals("device.geo.region", REGIONS[c], 2, 5) if c == own \
                    else r.sample(REGIONS[c], min(3, len(REGIONS[c])))
                regions = [x for x in regions if x in REGIONS[c]]
                branches.append(and_(eq("device.geo.country", c), is_in("device.geo.region", regions)))
            else:
                branches.append(eq("device.geo.country", c))
        city_pool = sorted({c for cs in self.w.cities.values() for c in cs})
        return and_(
            or_(*branches),
            self.maybe(0.3, is_in("device.geo.city", self.avoid("device.geo.city", city_pool, 1, 3), True)),
            self.maybe(0.3, is_in("device.geo.type", self.vals("device.geo.type", [1, 2, 3], 1, 2))),
        )

    def device(self):
        r = self.r
        oses = self.vals("device.os", list(OS_WEIGHTS), 1, 2)
        branches = []
        for o in oses:
            makes, osvs, types = DEVICES[o]
            types = sorted(set(types) | {2} if o in ("Windows", "macOS") else set(types))
            parts = [eq("device.os", o)]
            if o == (self.val("device.os") if self.has("device.os") else None):
                parts.append(is_in("device.devicetype", self.vals("device.devicetype", types, 1, 2)))
                parts.append(self.maybe(0.4, is_in("device.osv", self.vals("device.osv", osvs, 2, 3))))
            else:
                parts.append(is_in("device.devicetype", r.sample(types, 1)))
                parts.append(self.maybe(0.4, eq("device.make", r.choice(makes)[0])))
            branches.append(and_(*parts))
        return and_(
            or_(*branches),
            self.maybe(0.4, is_in("device.connectiontype", self.vals("device.connectiontype", [1, 2, 3, 6], 2, 3))),
        )

    def inventory(self):
        r = self.w.r
        site = and_(
            is_in("site.cat", self.vals("site.cat", self.w.iab[0][:60], 1, 3)),
            r.choice([
                lambda: is_in("site.domain", self.avoid("site.domain", self.w.domains[0][:80], 1, 3), True),
                lambda: is_in("site.domain", self.vals("site.domain", self.w.domains[0][:60], 2, 6)),
            ])(),
        )
        apps = self.w.apps[0]
        chosen = r.sample(apps[:60], r.randint(1, 3))
        if self.has("app.id"):
            own = next(a for a in apps if a["app.id"] == self.val("app.id"))
            chosen = [own] + [a for a in chosen if a is not own]
        app = and_(
            is_in("app.id", [a["app.id"] for a in chosen]),
            eq("app.privacypolicy", 1) if not self.has("app.privacypolicy") or self.val("app.privacypolicy") else None,
            is_in("app.publisher.id", [a["app.publisher.id"] for a in chosen]),
            self.maybe(0.4, is_in("app.domain", [a["app.domain"] for a in chosen])),
        )
        if self.has("app.id"):
            return or_(app, site)
        if self.has("site.id"):
            return or_(site, app)
        return or_(*r.sample([site, app], r.randint(1, 2)))

    def audience(self):
        """Nested segments, as in impr-req.txt: ((a OR b) AND c) OR …,
        and sometimes age and gender."""
        r = self.r
        segs = self.w.segments[0][:150]
        own = self.seed.get("user.data.segment.id", []) if self.seed else []

        def segments(n, include=None):
            vs = r.sample(segs, n)
            if include:
                vs = vs[: n - 1] + [include]
            return sorted(set(vs))

        branches = []
        for b in range(r.randint(2, 3)):
            # The first branch is the one a seeded request satisfies.
            hit = own and b == 0
            anyof = segments(r.randint(2, 3), r.choice(own) if hit else None)
            common = r.choice(own) if hit else r.choice(segs)
            # Excludes neither what the branch requires nor what the seed has.
            taken = set(anyof) | {common} | set(own)
            excl = [v for v in r.sample(segs, 3) if v not in taken][:2]
            branches.append(and_(
                or_(*(eq("user.data.segment.id", v) for v in anyof)),
                eq("user.data.segment.id", common),
                self.maybe(0.4, not_(is_in("user.data.segment.id", excl))) if excl else None,
            ))

        # Age, and sometimes gender, only on what a seeded request says: one
        # without them matches no term on them.
        demo = None
        if r.random() < 0.5 and (self.seed is None or self.has("user.yob")):
            lo, hi = sorted(r.sample(range(1955, 2006), 2))
            if self.has("user.yob"):
                y = self.val("user.yob")
                lo, hi = min(lo, y), max(hi, y)
            demo = between("user.yob", lo, hi)
            if r.random() < 0.4 and (self.seed is None or self.has("user.gender")):
                g = [self.val("user.gender")] if self.has("user.gender") else r.sample(["M", "F", "O"], 1)
                demo = and_(demo, is_in("user.gender", g))
        return and_(or_(*branches), demo)

    # The optional groups.

    def floor(self):
        r = self.r
        cap = r.choice([50, 100, 200, 400])
        if self.has("imp.bidfloor"):
            cap = max(cap, self.val("imp.bidfloor"))
        deals = self.vals("imp.pmp.deals.id", self.w.deals[0][:20], 1, 3)
        open_market = and_(cmp("imp.bidfloor", "<=", cap),
                           cmp("tmax", ">=", r.choice([80, 100, 120])) if not self.has("tmax") or self.val("tmax") >= 120 else None)
        if self.has("imp.pmp.deals.id"):
            return or_(is_in("imp.pmp.deals.id", deals), open_market)
        return or_(open_market, self.maybe(0.5, is_in("imp.pmp.deals.id", deals)))

    def brand_safety(self):
        adomain = self.r.choice([d for d in self.w.adomains[0] if not self.seed or d not in self.seed.get("badv", [])])
        cats = self.avoid("bcat", self.w.iab[0][:40], 1, 2)
        return and_(not_(eq("badv", adomain)), is_in("bcat", cats, True))

    def compliance(self):
        if self.seed and (self.val("regs.coppa") or self.val("device.dnt")):
            return eq("regs.coppa", self.val("regs.coppa"))
        return and_(eq("regs.coppa", 0),
                    not_(and_(eq("device.dnt", 1), is_in("device.geo.country", ["DEU", "FRA", "GBR"]))))

    def locale(self):
        langs = self.vals("device.language", LANGUAGES, 1, 3)
        carriers = self.vals("device.carrier", CARRIERS, 1, 3)
        return or_(is_in("device.language", langs), is_in("device.carrier", carriers))

    def build(self):
        groups = [self.format(), self.geo(), self.device(), self.inventory(), self.audience()]
        extra = [self.floor, self.brand_safety, self.compliance, self.locale]
        groups += [g() for g in self.r.sample(extra, self.r.randint(2, 4))]
        return and_(*groups)


def document(w: World, fake: Faker, n: int):
    return (f"{{id={n} campaign={lit(fake.catch_phrase())} "
            f"advertiser={lit(fake.company())} adomain={lit(w.pick(w.adomains))} "
            f"price={w.r.randint(50, 1500)}}}")


def match(fields):
    return "MATCH {" + " ".join(f"{k}={lit(v)}" for k, v in fields) + "}"


def main():
    p = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    p.add_argument("--exprs", type=int, default=100, help="INSERTs (default 100)")
    p.add_argument("--matches", type=int, default=1000, help="MATCHes (default 1000)")
    p.add_argument("--seed", type=int, default=8, help="random seed (default 8)")
    p.add_argument("--seeded", type=float, default=0.3,
                   help="share of expressions built to match a request (default 0.3)")
    p.add_argument("--max-conjunctions", type=int, default=500,
                   help="largest DNF an expression may expand to (default 500)")
    a = p.parse_args()

    r = random.Random(a.seed)
    Faker.seed(a.seed)
    fake = Faker("en_US")
    w = World(r, fake)
    out = sys.stdout

    # The seeded expressions' requests, whose impressions join the MATCHes.
    seeded_matches = []
    exprs, sizes, depths = [], [], []
    misses = 0
    for n in range(a.exprs):
        for _ in range(100):
            seed = None
            if r.random() < a.seeded:
                shared, imps = request(w)
                imp = r.choice(imps)
                seed = fields(shared + imp)
            expr = Campaign(w, seed).build()
            if dnf(expr) <= a.max_conjunctions:
                break
        if seed is not None:
            seeded_matches.append(shared + imp)
            misses += not holds(expr, seed)
        exprs.append(expr)
        sizes.append(dnf(expr))
        depths.append(depth(expr))
        out.write(f"INSERT {render(expr)} MATCHING {document(w, fake, n)}\n")

    seeded_matches = seeded_matches[: a.matches]
    matches = []
    while len(matches) < a.matches - len(seeded_matches):
        shared, imps = request(w)
        matches += [shared + imp for imp in imps]
    matches = matches[: a.matches - len(seeded_matches)] + seeded_matches
    r.shuffle(matches)
    for m in matches:
        out.write(match(m) + "\n")

    # What rump should answer, to check it by.
    found = [sum(holds(e, fields(m)) for e in exprs) for m in matches]
    sizes.sort()
    print(f"{a.exprs} INSERTs ({len(seeded_matches)} seeded), {len(matches)} MATCHes. "
          f"DNF conjunctions: median {sizes[len(sizes) // 2]}, max {sizes[-1]}; "
          f"depth max {max(depths)}. Expect {sum(map(bool, found))} MATCHes "
          f"to find {sum(found)} documents.", file=sys.stderr)
    if misses:
        sys.exit(f"bug: {misses} seeded expressions don't match their requests")


def fields(pairs):
    """`pairs` as a dict of value lists."""
    out = {}
    for k, v in pairs:
        out.setdefault(k, []).append(v)
    return out


if __name__ == "__main__":
    main()
