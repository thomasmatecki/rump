window.BENCHMARK_DATA = {
  "lastUpdate": 1793877803379,
  "repoUrl": "https://github.com/thomasmatecki/rump",
  "entries": {
    "Benchmark": [
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "distinct": true,
          "id": "c2b99a4fa50a3e2bc25e0b43fc77d256bd63badc",
          "message": "Publish benchmark results to a gh-pages branch, not main\n\nThe action fetches the results branch into a local branch of the same\nname, and git refuses to fetch into main while it is checked out.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS",
          "timestamp": "2026-11-05T11:07:30Z",
          "tree_id": "78508c4b847fe4899561d767ec2715c10a3c5512",
          "url": "https://github.com/thomasmatecki/rump/commit/c2b99a4fa50a3e2bc25e0b43fc77d256bd63badc"
        },
        "date": 1793877802658,
        "tool": "cargo",
        "benches": [
          {
            "name": "match_iter/mixed/1000",
            "value": 570286,
            "range": "± 3321",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 14414,
            "range": "± 117",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 756,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 4416600,
            "range": "± 126572",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 106217,
            "range": "± 544",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 4503,
            "range": "± 373",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 38701292,
            "range": "± 397612",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 1790819,
            "range": "± 30815",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 43162,
            "range": "± 404",
            "unit": "ns/iter"
          },
          {
            "name": "insert/1000",
            "value": 1308248,
            "range": "± 55766",
            "unit": "ns/iter"
          },
          {
            "name": "insert/10000",
            "value": 12506986,
            "range": "± 299641",
            "unit": "ns/iter"
          },
          {
            "name": "insert/100000",
            "value": 152939683,
            "range": "± 7522265",
            "unit": "ns/iter"
          }
        ]
      }
    ]
  }
}