window.BENCHMARK_DATA = {
  "lastUpdate": 1796271060965,
  "repoUrl": "https://github.com/thomasmatecki/rump",
  "entries": {
    "Relative to baseline": [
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
          "id": "8b3cddb8998bcba1d15235ac217887d66a4dc752",
          "message": "Bump wiki: #16 closed\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS",
          "timestamp": "2026-11-05T20:07:26Z",
          "tree_id": "96875ec514705d9b8d56900b9ff7979f63d13763",
          "url": "https://github.com/thomasmatecki/rump/commit/8b3cddb8998bcba1d15235ac217887d66a4dc752"
        },
        "date": 1793917412208,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 74.58,
            "unit": "% of baseline",
            "extra": "head 3,062.1 µs, baseline 4,105.8 µs, noise 0.1%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 100.18,
            "unit": "% of baseline",
            "extra": "head 4,982.2 µs, baseline 4,973.1 µs, noise 0.8%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 35.92,
            "unit": "% of baseline",
            "extra": "head 323.7 µs, baseline 901.1 µs, noise 0.4%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 31.19,
            "unit": "% of baseline",
            "extra": "head 2,643.6 µs, baseline 8,476.3 µs, noise 0.4%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 29.54,
            "unit": "% of baseline",
            "extra": "head 25,640.0 µs, baseline 86,789.9 µs, noise 3.9%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 99.05,
            "unit": "% of baseline",
            "extra": "head 6.2 µs, baseline 6.2 µs, noise 0.0%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 99.23,
            "unit": "% of baseline",
            "extra": "head 50.9 µs, baseline 51.3 µs, noise 0.2%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 101.36,
            "unit": "% of baseline",
            "extra": "head 1,115.7 µs, baseline 1,100.7 µs, noise 0.7%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 96.67,
            "unit": "% of baseline",
            "extra": "head 293.4 µs, baseline 303.5 µs, noise 4.6%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 101.64,
            "unit": "% of baseline",
            "extra": "head 2,850.8 µs, baseline 2,804.9 µs, noise 0.2%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 102.04,
            "unit": "% of baseline",
            "extra": "head 25,352.5 µs, baseline 24,844.8 µs, noise 0.3%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 93.3,
            "unit": "% of baseline",
            "extra": "head 0.4 µs, baseline 0.4 µs, noise 1.9%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 97.42,
            "unit": "% of baseline",
            "extra": "head 2.2 µs, baseline 2.2 µs, noise 0.1%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 103.29,
            "unit": "% of baseline",
            "extra": "head 22.6 µs, baseline 21.9 µs, noise 1.2%, AMD EPYC 9V45 96-Core Processor"
          }
        ]
      },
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
          "id": "d476b2a742178a0ed2ea873f451355350fa25ee1",
          "message": "Bump wiki: #15 and #26 closed\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS",
          "timestamp": "2026-11-05T22:38:55Z",
          "tree_id": "0fff8a8a63ed7454979a048d2f2d9ec6c62340d9",
          "url": "https://github.com/thomasmatecki/rump/commit/d476b2a742178a0ed2ea873f451355350fa25ee1"
        },
        "date": 1793926228276,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 72.85,
            "unit": "% of baseline",
            "extra": "head 4,022.4 µs, baseline 5,521.3 µs, noise 0.1%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 70.04,
            "unit": "% of baseline",
            "extra": "head 3,864.2 µs, baseline 5,517.0 µs, noise 0.1%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 36.8,
            "unit": "% of baseline",
            "extra": "head 449.9 µs, baseline 1,222.6 µs, noise 0.2%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 32.57,
            "unit": "% of baseline",
            "extra": "head 3,855.9 µs, baseline 11,839.6 µs, noise 1.0%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 32.01,
            "unit": "% of baseline",
            "extra": "head 40,043.2 µs, baseline 125,087.4 µs, noise 1.3%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 102.79,
            "unit": "% of baseline",
            "extra": "head 9.6 µs, baseline 9.3 µs, noise 7.2%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 83.72,
            "unit": "% of baseline",
            "extra": "head 76.0 µs, baseline 90.8 µs, noise 2.6%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 100.08,
            "unit": "% of baseline",
            "extra": "head 1,329.1 µs, baseline 1,328.1 µs, noise 0.7%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 103.23,
            "unit": "% of baseline",
            "extra": "head 351.9 µs, baseline 340.9 µs, noise 0.7%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 100.87,
            "unit": "% of baseline",
            "extra": "head 3,380.2 µs, baseline 3,351.0 µs, noise 0.0%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 98.85,
            "unit": "% of baseline",
            "extra": "head 29,280.3 µs, baseline 29,621.9 µs, noise 0.2%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 99.73,
            "unit": "% of baseline",
            "extra": "head 0.6 µs, baseline 0.6 µs, noise 1.7%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 99.06,
            "unit": "% of baseline",
            "extra": "head 3.3 µs, baseline 3.4 µs, noise 4.9%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 98.52,
            "unit": "% of baseline",
            "extra": "head 32.4 µs, baseline 32.9 µs, noise 0.7%, AMD EPYC 9V74 80-Core Processor"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7ed8de3bfd85a8be7649277291b535daab5765d3",
          "message": "Merge pull request #27 from thomasmatecki/serialization\n\nSerialization",
          "timestamp": "2026-11-06T22:20:21-05:00",
          "tree_id": "2f67067a19c6f4c6b39d5350360d152e3ae25643",
          "url": "https://github.com/thomasmatecki/rump/commit/7ed8de3bfd85a8be7649277291b535daab5765d3"
        },
        "date": 1794022037701,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 74.03,
            "unit": "% of baseline",
            "extra": "head 3,147.8 µs, baseline 4,252.1 µs, noise 5.6%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 64.14,
            "unit": "% of baseline",
            "extra": "head 3,318.8 µs, baseline 5,174.5 µs, noise 7.0%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 36.7,
            "unit": "% of baseline",
            "extra": "head 344.8 µs, baseline 939.5 µs, noise 6.6%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 31.4,
            "unit": "% of baseline",
            "extra": "head 2,821.3 µs, baseline 8,985.9 µs, noise 7.9%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 31.51,
            "unit": "% of baseline",
            "extra": "head 29,131.4 µs, baseline 92,450.8 µs, noise 12.1%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 97.59,
            "unit": "% of baseline",
            "extra": "head 6.5 µs, baseline 6.6 µs, noise 13.0%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 96.91,
            "unit": "% of baseline",
            "extra": "head 51.7 µs, baseline 53.3 µs, noise 5.1%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 94.24,
            "unit": "% of baseline",
            "extra": "head 1,081.2 µs, baseline 1,147.3 µs, noise 7.5%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 96.33,
            "unit": "% of baseline",
            "extra": "head 293.5 µs, baseline 304.7 µs, noise 6.8%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 94.95,
            "unit": "% of baseline",
            "extra": "head 2,778.6 µs, baseline 2,926.2 µs, noise 5.8%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 95.68,
            "unit": "% of baseline",
            "extra": "head 24,901.7 µs, baseline 26,025.8 µs, noise 6.5%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 90.31,
            "unit": "% of baseline",
            "extra": "head 0.4 µs, baseline 0.4 µs, noise 1.3%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 94.07,
            "unit": "% of baseline",
            "extra": "head 2.2 µs, baseline 2.3 µs, noise 1.6%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 109.61,
            "unit": "% of baseline",
            "extra": "head 25.0 µs, baseline 22.8 µs, noise 3.4%, AMD EPYC 9V45 96-Core Processor"
          }
        ]
      },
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
          "id": "6573a4d83cf67f21271fe1dc19ed0ad1923ee1eb",
          "message": "Remove MATCH projections (| {&field, $field}) for now\n\nProjections aren't needed yet, so drop them rather than carry them: the\ngrammar's \"|\" ProjectionList, ast::Projection and Command::Match's\nprojection field, Engine's project(), and wire::Projection. With no\nprojection building documents, Response::Documents borrows plainly\n(Vec<&Document>) instead of holding Cows.\n\nThe README and docs/commands.md no longer describe piping. The lexer\nstill knows the |, & and $ tokens; the grammar no longer accepts them.\n\nThe feature is kept on the match-projections branch, as a revert of\nthis commit, to revisit later.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS",
          "timestamp": "2026-11-07T03:29:21Z",
          "tree_id": "81eb01f9b3425927e7dd5de3167639dcb68e5d10",
          "url": "https://github.com/thomasmatecki/rump/commit/6573a4d83cf67f21271fe1dc19ed0ad1923ee1eb"
        },
        "date": 1794022840250,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 71.09,
            "unit": "% of baseline",
            "extra": "head 3,624.0 µs, baseline 5,097.5 µs, noise 0.9%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "engine/match/10000",
            "value": 64.12,
            "unit": "% of baseline",
            "extra": "head 3,870.2 µs, baseline 6,036.0 µs, noise 1.3%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "insert/1000",
            "value": 34.38,
            "unit": "% of baseline",
            "extra": "head 390.6 µs, baseline 1,136.1 µs, noise 0.0%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "insert/10000",
            "value": 30.57,
            "unit": "% of baseline",
            "extra": "head 3,312.6 µs, baseline 10,835.1 µs, noise 0.2%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "insert/100000",
            "value": 32.62,
            "unit": "% of baseline",
            "extra": "head 37,205.6 µs, baseline 114,051.1 µs, noise 0.1%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 106.73,
            "unit": "% of baseline",
            "extra": "head 8.9 µs, baseline 8.4 µs, noise 0.2%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 98.85,
            "unit": "% of baseline",
            "extra": "head 116.9 µs, baseline 118.2 µs, noise 0.2%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 100.74,
            "unit": "% of baseline",
            "extra": "head 1,378.1 µs, baseline 1,368.0 µs, noise 0.3%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 100.54,
            "unit": "% of baseline",
            "extra": "head 411.9 µs, baseline 409.7 µs, noise 0.1%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 100.24,
            "unit": "% of baseline",
            "extra": "head 3,454.1 µs, baseline 3,446.0 µs, noise 0.6%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 100.73,
            "unit": "% of baseline",
            "extra": "head 30,283.8 µs, baseline 30,064.0 µs, noise 0.1%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 94.61,
            "unit": "% of baseline",
            "extra": "head 0.5 µs, baseline 0.5 µs, noise 1.2%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 92.85,
            "unit": "% of baseline",
            "extra": "head 2.7 µs, baseline 2.9 µs, noise 0.6%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 93.79,
            "unit": "% of baseline",
            "extra": "head 26.8 µs, baseline 28.6 µs, noise 0.2%, Intel(R) Xeon(R) 6975P-C"
          }
        ]
      },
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
          "id": "73515545cb1ed6b79640c6d896a071e93dad5b0b",
          "message": "Add OWNERSHIP.md: copyright, licensing, contributions and the name\n\nStates who owns rump (code, docs and wiki), summarizes the BSL terms and\nthe commercial license, lists third-party crates and their licenses, and\nsays outside contributions aren't accepted for now, so the owner stays\nfree to license rump commercially. \"rump\" and its logo are claimed as\ntrademarks: forks must rename, and other uses need permission.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS",
          "timestamp": "2026-11-07T03:41:15Z",
          "tree_id": "b38ccbe546dc30ec3127de7405e7a4eaa3b5b71d",
          "url": "https://github.com/thomasmatecki/rump/commit/73515545cb1ed6b79640c6d896a071e93dad5b0b"
        },
        "date": 1794023356984,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 71.52,
            "unit": "% of baseline",
            "extra": "head 3,947.9 µs, baseline 5,519.9 µs, noise 0.7%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 70.19,
            "unit": "% of baseline",
            "extra": "head 3,851.9 µs, baseline 5,487.5 µs, noise 0.5%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 37.01,
            "unit": "% of baseline",
            "extra": "head 451.7 µs, baseline 1,220.5 µs, noise 0.1%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 33.17,
            "unit": "% of baseline",
            "extra": "head 3,854.8 µs, baseline 11,622.4 µs, noise 0.3%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 31.94,
            "unit": "% of baseline",
            "extra": "head 38,330.3 µs, baseline 120,018.5 µs, noise 1.5%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 105.3,
            "unit": "% of baseline",
            "extra": "head 9.5 µs, baseline 9.0 µs, noise 1.0%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 105.81,
            "unit": "% of baseline",
            "extra": "head 95.4 µs, baseline 90.1 µs, noise 7.5%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 100.31,
            "unit": "% of baseline",
            "extra": "head 1,336.5 µs, baseline 1,332.4 µs, noise 1.8%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 105.44,
            "unit": "% of baseline",
            "extra": "head 363.3 µs, baseline 344.5 µs, noise 4.7%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 101.8,
            "unit": "% of baseline",
            "extra": "head 3,408.0 µs, baseline 3,347.9 µs, noise 0.1%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 101.69,
            "unit": "% of baseline",
            "extra": "head 29,801.7 µs, baseline 29,305.6 µs, noise 0.2%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 97.76,
            "unit": "% of baseline",
            "extra": "head 0.6 µs, baseline 0.6 µs, noise 0.2%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 100.01,
            "unit": "% of baseline",
            "extra": "head 3.3 µs, baseline 3.3 µs, noise 1.5%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 98.33,
            "unit": "% of baseline",
            "extra": "head 32.7 µs, baseline 33.2 µs, noise 1.8%, AMD EPYC 9V74 80-Core Processor"
          }
        ]
      },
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
          "id": "6f0fc45e197856ee489e76a97b528c665fc862e4",
          "message": "[readability] Name the borrowed assignment: Assignment<'a> = [KeyValueRef<'a>]\n\nEngine::match_ took &[KeyValueRef] while Assignment named an owned\nVec<KeyValue> that only benches and tests still used. Assignment now\nnames what a MATCH actually carries, the borrowed slice, and match_\ntakes &Assignment. The benches and tests build Vec<KeyValue> directly;\nmatch_iter still takes either.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS",
          "timestamp": "2026-11-07T04:07:49Z",
          "tree_id": "9a5ab4ca7a63d2be0842b0da7e260ba488ad5029",
          "url": "https://github.com/thomasmatecki/rump/commit/6f0fc45e197856ee489e76a97b528c665fc862e4"
        },
        "date": 1794024971179,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 71.15,
            "unit": "% of baseline",
            "extra": "head 3,975.4 µs, baseline 5,587.2 µs, noise 0.4%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 66.17,
            "unit": "% of baseline",
            "extra": "head 3,810.4 µs, baseline 5,758.1 µs, noise 2.7%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 36.64,
            "unit": "% of baseline",
            "extra": "head 447.7 µs, baseline 1,222.0 µs, noise 0.1%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 32.52,
            "unit": "% of baseline",
            "extra": "head 3,889.0 µs, baseline 11,958.6 µs, noise 2.0%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 31.92,
            "unit": "% of baseline",
            "extra": "head 41,090.9 µs, baseline 128,737.7 µs, noise 4.0%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 103.54,
            "unit": "% of baseline",
            "extra": "head 9.4 µs, baseline 9.1 µs, noise 3.0%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 96.44,
            "unit": "% of baseline",
            "extra": "head 79.6 µs, baseline 82.5 µs, noise 21.1%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 102.23,
            "unit": "% of baseline",
            "extra": "head 1,355.3 µs, baseline 1,325.7 µs, noise 0.3%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 98.83,
            "unit": "% of baseline",
            "extra": "head 343.7 µs, baseline 347.8 µs, noise 1.8%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 99.35,
            "unit": "% of baseline",
            "extra": "head 3,337.9 µs, baseline 3,359.8 µs, noise 0.4%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 99.37,
            "unit": "% of baseline",
            "extra": "head 29,405.6 µs, baseline 29,591.8 µs, noise 0.2%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 97.49,
            "unit": "% of baseline",
            "extra": "head 0.6 µs, baseline 0.6 µs, noise 2.6%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 100.54,
            "unit": "% of baseline",
            "extra": "head 3.3 µs, baseline 3.3 µs, noise 0.1%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 99.88,
            "unit": "% of baseline",
            "extra": "head 32.8 µs, baseline 32.8 µs, noise 0.7%, AMD EPYC 9V74 80-Core Processor"
          }
        ]
      },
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
          "id": "154fea05864da2c0244d14e1b32e69daa2df6f5b",
          "message": "[readability] Move test-only helpers into the test modules\n\nmatch_lists_for, posting_list_count and MatchLine::merged become impl\nblocks in their modules' tests. MatchList::size stays on the type, gated\nto tests, since index's tests use it and only match_list can read its\nlines. MatchList's Index and IndexMut impls had no users and are gone.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS",
          "timestamp": "2026-11-13T11:33:15Z",
          "tree_id": "375c27203f95f8ce2390c9291c33ece1f63ed91a",
          "url": "https://github.com/thomasmatecki/rump/commit/154fea05864da2c0244d14e1b32e69daa2df6f5b"
        },
        "date": 1794575207068,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 72.18,
            "unit": "% of baseline",
            "extra": "head 4,600.0 µs, baseline 6,373.3 µs, noise 0.6%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "engine/match/10000",
            "value": 63.68,
            "unit": "% of baseline",
            "extra": "head 4,876.7 µs, baseline 7,658.6 µs, noise 0.3%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "insert/1000",
            "value": 36.05,
            "unit": "% of baseline",
            "extra": "head 506.1 µs, baseline 1,403.9 µs, noise 0.9%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "insert/10000",
            "value": 30.99,
            "unit": "% of baseline",
            "extra": "head 4,138.7 µs, baseline 13,353.9 µs, noise 0.3%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "insert/100000",
            "value": 32.28,
            "unit": "% of baseline",
            "extra": "head 45,389.8 µs, baseline 140,611.9 µs, noise 1.5%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 99.31,
            "unit": "% of baseline",
            "extra": "head 10.1 µs, baseline 10.2 µs, noise 4.3%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 96.24,
            "unit": "% of baseline",
            "extra": "head 148.9 µs, baseline 154.7 µs, noise 4.1%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 99.62,
            "unit": "% of baseline",
            "extra": "head 1,710.2 µs, baseline 1,716.7 µs, noise 3.3%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 97.35,
            "unit": "% of baseline",
            "extra": "head 504.3 µs, baseline 518.0 µs, noise 0.5%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 100.88,
            "unit": "% of baseline",
            "extra": "head 4,316.5 µs, baseline 4,278.7 µs, noise 0.1%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 101.19,
            "unit": "% of baseline",
            "extra": "head 38,398.7 µs, baseline 37,946.9 µs, noise 2.5%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 98.22,
            "unit": "% of baseline",
            "extra": "head 0.6 µs, baseline 0.6 µs, noise 2.7%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 101.92,
            "unit": "% of baseline",
            "extra": "head 3.5 µs, baseline 3.4 µs, noise 3.8%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 98.48,
            "unit": "% of baseline",
            "extra": "head 33.0 µs, baseline 33.5 µs, noise 3.1%, INTEL(R) XEON(R) PLATINUM 8573C"
          }
        ]
      },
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
          "id": "69f6fa31e8b1f24633a943f3330bb4414a5e3668",
          "message": "Bump wiki: INDEX-TYPES class diagram\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS",
          "timestamp": "2026-11-13T13:00:44Z",
          "tree_id": "0228cb05b094db9ce2c6fd43600664e543bc9e3c",
          "url": "https://github.com/thomasmatecki/rump/commit/69f6fa31e8b1f24633a943f3330bb4414a5e3668"
        },
        "date": 1794575387688,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 67.57,
            "unit": "% of baseline",
            "extra": "head 4,994.5 µs, baseline 7,392.0 µs, noise 14.7%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 66.44,
            "unit": "% of baseline",
            "extra": "head 4,458.0 µs, baseline 6,710.0 µs, noise 0.5%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 36.94,
            "unit": "% of baseline",
            "extra": "head 569.9 µs, baseline 1,543.0 µs, noise 0.0%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 32.67,
            "unit": "% of baseline",
            "extra": "head 4,997.1 µs, baseline 15,294.4 µs, noise 4.2%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 31.96,
            "unit": "% of baseline",
            "extra": "head 51,630.5 µs, baseline 161,547.8 µs, noise 2.2%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 102.61,
            "unit": "% of baseline",
            "extra": "head 11.4 µs, baseline 11.1 µs, noise 1.4%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 98.66,
            "unit": "% of baseline",
            "extra": "head 151.3 µs, baseline 153.4 µs, noise 0.7%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 99.13,
            "unit": "% of baseline",
            "extra": "head 1,561.0 µs, baseline 1,574.7 µs, noise 0.0%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 110.44,
            "unit": "% of baseline",
            "extra": "head 513.9 µs, baseline 465.3 µs, noise 0.3%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 100.93,
            "unit": "% of baseline",
            "extra": "head 3,948.9 µs, baseline 3,912.7 µs, noise 0.6%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 100.09,
            "unit": "% of baseline",
            "extra": "head 34,771.0 µs, baseline 34,738.4 µs, noise 0.0%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 98.26,
            "unit": "% of baseline",
            "extra": "head 0.7 µs, baseline 0.7 µs, noise 2.3%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 99.25,
            "unit": "% of baseline",
            "extra": "head 4.2 µs, baseline 4.2 µs, noise 0.7%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 110.65,
            "unit": "% of baseline",
            "extra": "head 46.5 µs, baseline 42.0 µs, noise 0.0%, AMD EPYC 7763 64-Core Processor"
          }
        ]
      },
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
          "id": "a2329c1a9d34195dffd824c9efdb4f9136dfad6e",
          "message": "[readability] Call the assignment's keys attributes; drop the one-value assumption\n\nDocs about a MATCH assignment now say attribute where they said key;\nthe stored expressions' terms and the index's (key, value) lists keep\nkey. MatchLine's docs no longer claim most attributes have one value:\nSingle is the no-merge case, Merged pays only where an attribute has\nseveral.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS",
          "timestamp": "2026-11-13T14:52:08Z",
          "tree_id": "6c57dd2f3ab432b6776eb462b2cf23163d1f69a9",
          "url": "https://github.com/thomasmatecki/rump/commit/a2329c1a9d34195dffd824c9efdb4f9136dfad6e"
        },
        "date": 1794585458791,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 73.36,
            "unit": "% of baseline",
            "extra": "head 3,176.4 µs, baseline 4,330.0 µs, noise 0.4%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 58.91,
            "unit": "% of baseline",
            "extra": "head 3,108.4 µs, baseline 5,276.9 µs, noise 6.2%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 35.03,
            "unit": "% of baseline",
            "extra": "head 331.8 µs, baseline 947.1 µs, noise 2.1%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 32.19,
            "unit": "% of baseline",
            "extra": "head 2,817.4 µs, baseline 8,752.4 µs, noise 4.4%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 31.52,
            "unit": "% of baseline",
            "extra": "head 28,959.6 µs, baseline 91,875.0 µs, noise 3.6%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 90.21,
            "unit": "% of baseline",
            "extra": "head 5.9 µs, baseline 6.6 µs, noise 1.7%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 86.11,
            "unit": "% of baseline",
            "extra": "head 46.5 µs, baseline 54.0 µs, noise 2.1%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 92.61,
            "unit": "% of baseline",
            "extra": "head 1,063.6 µs, baseline 1,148.5 µs, noise 0.3%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 94.93,
            "unit": "% of baseline",
            "extra": "head 299.0 µs, baseline 314.9 µs, noise 4.6%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 90.82,
            "unit": "% of baseline",
            "extra": "head 2,734.1 µs, baseline 3,010.4 µs, noise 2.0%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 88.98,
            "unit": "% of baseline",
            "extra": "head 23,710.4 µs, baseline 26,645.8 µs, noise 1.4%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 95.42,
            "unit": "% of baseline",
            "extra": "head 0.4 µs, baseline 0.4 µs, noise 0.6%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 84.95,
            "unit": "% of baseline",
            "extra": "head 1.9 µs, baseline 2.3 µs, noise 2.4%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 81.03,
            "unit": "% of baseline",
            "extra": "head 18.9 µs, baseline 23.4 µs, noise 1.8%, AMD EPYC 9V45 96-Core Processor"
          }
        ]
      },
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
          "id": "b1095d532cac8efd6402b562f3ba9d53d7043f50",
          "message": "reorg & doc",
          "timestamp": "2026-11-14T13:31:28Z",
          "tree_id": "c215529a121d9de4a95b9cde8c66d4c1883aca1c",
          "url": "https://github.com/thomasmatecki/rump/commit/b1095d532cac8efd6402b562f3ba9d53d7043f50"
        },
        "date": 1794663507052,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 73.04,
            "unit": "% of baseline",
            "extra": "head 3,016.2 µs, baseline 4,129.7 µs, noise 0.2%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 58.21,
            "unit": "% of baseline",
            "extra": "head 2,932.3 µs, baseline 5,037.7 µs, noise 0.4%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 36.8,
            "unit": "% of baseline",
            "extra": "head 332.6 µs, baseline 904.0 µs, noise 0.5%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 31.86,
            "unit": "% of baseline",
            "extra": "head 2,703.1 µs, baseline 8,485.0 µs, noise 1.6%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 30.15,
            "unit": "% of baseline",
            "extra": "head 26,674.3 µs, baseline 88,471.0 µs, noise 2.7%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 87.47,
            "unit": "% of baseline",
            "extra": "head 5.5 µs, baseline 6.3 µs, noise 1.3%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 87.22,
            "unit": "% of baseline",
            "extra": "head 46.3 µs, baseline 53.1 µs, noise 6.4%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 94.18,
            "unit": "% of baseline",
            "extra": "head 1,032.2 µs, baseline 1,096.0 µs, noise 0.3%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 90.54,
            "unit": "% of baseline",
            "extra": "head 269.8 µs, baseline 298.0 µs, noise 2.6%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 92.32,
            "unit": "% of baseline",
            "extra": "head 2,640.2 µs, baseline 2,859.9 µs, noise 1.2%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 89.1,
            "unit": "% of baseline",
            "extra": "head 22,524.9 µs, baseline 25,280.6 µs, noise 0.0%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 91.49,
            "unit": "% of baseline",
            "extra": "head 0.3 µs, baseline 0.4 µs, noise 1.4%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 84.39,
            "unit": "% of baseline",
            "extra": "head 1.8 µs, baseline 2.2 µs, noise 0.2%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 81.39,
            "unit": "% of baseline",
            "extra": "head 18.6 µs, baseline 22.9 µs, noise 5.1%, AMD EPYC 9V45 96-Core Processor"
          }
        ]
      },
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
          "id": "98a6d03f60f0931597873dfe16270e08397de207",
          "message": "Scaffold Spaces & Sessions",
          "timestamp": "2026-11-14T16:28:21Z",
          "tree_id": "735424ad9ccafade333f9a2d9f231c0467d692d6",
          "url": "https://github.com/thomasmatecki/rump/commit/98a6d03f60f0931597873dfe16270e08397de207"
        },
        "date": 1794674118305,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 70.36,
            "unit": "% of baseline",
            "extra": "head 2,978.4 µs, baseline 4,232.9 µs, noise 3.1%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 57.02,
            "unit": "% of baseline",
            "extra": "head 2,993.9 µs, baseline 5,250.6 µs, noise 10.0%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 33.29,
            "unit": "% of baseline",
            "extra": "head 306.9 µs, baseline 921.9 µs, noise 6.0%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 28.49,
            "unit": "% of baseline",
            "extra": "head 2,585.2 µs, baseline 9,074.3 µs, noise 16.2%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 27.23,
            "unit": "% of baseline",
            "extra": "head 25,506.5 µs, baseline 93,658.7 µs, noise 16.5%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 89.66,
            "unit": "% of baseline",
            "extra": "head 5.5 µs, baseline 6.2 µs, noise 0.1%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 88.15,
            "unit": "% of baseline",
            "extra": "head 45.7 µs, baseline 51.8 µs, noise 5.2%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 94.51,
            "unit": "% of baseline",
            "extra": "head 1,047.2 µs, baseline 1,108.0 µs, noise 4.4%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 92.67,
            "unit": "% of baseline",
            "extra": "head 272.6 µs, baseline 294.1 µs, noise 2.5%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 92.83,
            "unit": "% of baseline",
            "extra": "head 2,634.0 µs, baseline 2,837.4 µs, noise 0.6%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 89.22,
            "unit": "% of baseline",
            "extra": "head 22,683.0 µs, baseline 25,423.0 µs, noise 2.2%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 90.78,
            "unit": "% of baseline",
            "extra": "head 0.3 µs, baseline 0.4 µs, noise 1.6%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 82.32,
            "unit": "% of baseline",
            "extra": "head 1.8 µs, baseline 2.2 µs, noise 2.0%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 81.42,
            "unit": "% of baseline",
            "extra": "head 18.5 µs, baseline 22.7 µs, noise 5.0%, AMD EPYC 9V45 96-Core Processor"
          }
        ]
      },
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
          "id": "afd27eaec39dc82bfe19892763a51f0ab65bd658",
          "message": "Pull command parsing up",
          "timestamp": "2026-11-14T16:43:20Z",
          "tree_id": "a9a8ab63aba060c6103b04c52aca529a299d58ea",
          "url": "https://github.com/thomasmatecki/rump/commit/afd27eaec39dc82bfe19892763a51f0ab65bd658"
        },
        "date": 1794675066612,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 72,
            "unit": "% of baseline",
            "extra": "head 3,964.5 µs, baseline 5,506.4 µs, noise 0.6%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 63.43,
            "unit": "% of baseline",
            "extra": "head 3,501.8 µs, baseline 5,520.5 µs, noise 0.7%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 37.7,
            "unit": "% of baseline",
            "extra": "head 460.9 µs, baseline 1,222.6 µs, noise 0.1%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 32.92,
            "unit": "% of baseline",
            "extra": "head 3,866.2 µs, baseline 11,742.5 µs, noise 0.4%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 30.84,
            "unit": "% of baseline",
            "extra": "head 38,535.2 µs, baseline 124,932.2 µs, noise 0.1%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 87.16,
            "unit": "% of baseline",
            "extra": "head 7.9 µs, baseline 9.1 µs, noise 3.4%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 87.01,
            "unit": "% of baseline",
            "extra": "head 63.1 µs, baseline 72.5 µs, noise 1.6%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 96.06,
            "unit": "% of baseline",
            "extra": "head 1,270.8 µs, baseline 1,322.9 µs, noise 0.7%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 88.16,
            "unit": "% of baseline",
            "extra": "head 296.2 µs, baseline 336.0 µs, noise 1.2%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 91.5,
            "unit": "% of baseline",
            "extra": "head 3,059.9 µs, baseline 3,344.2 µs, noise 0.2%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 87.59,
            "unit": "% of baseline",
            "extra": "head 25,945.7 µs, baseline 29,620.4 µs, noise 0.5%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 83.88,
            "unit": "% of baseline",
            "extra": "head 0.5 µs, baseline 0.5 µs, noise 0.1%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 73.9,
            "unit": "% of baseline",
            "extra": "head 2.5 µs, baseline 3.4 µs, noise 3.4%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 75.69,
            "unit": "% of baseline",
            "extra": "head 25.0 µs, baseline 33.1 µs, noise 0.7%, AMD EPYC 9V74 80-Core Processor"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "776c4c8c57147ce28354cf741392f4027d31f791",
          "message": "Merge pull request #29 from thomasmatecki/flat-boolean-expr\n\n[performance] Flat, typed BooleanExpr",
          "timestamp": "2026-11-14T12:49:48-05:00",
          "tree_id": "6f9aa809792120fc66ec56a939a4c6fb2719b6eb",
          "url": "https://github.com/thomasmatecki/rump/commit/776c4c8c57147ce28354cf741392f4027d31f791"
        },
        "date": 1794679053713,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 78.68,
            "unit": "% of baseline",
            "extra": "head 4,361.0 µs, baseline 5,542.6 µs, noise 1.3%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 63.31,
            "unit": "% of baseline",
            "extra": "head 3,485.5 µs, baseline 5,505.1 µs, noise 0.1%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 37.79,
            "unit": "% of baseline",
            "extra": "head 463.6 µs, baseline 1,226.8 µs, noise 0.8%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 32.71,
            "unit": "% of baseline",
            "extra": "head 3,866.1 µs, baseline 11,819.1 µs, noise 0.1%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 31.55,
            "unit": "% of baseline",
            "extra": "head 38,858.6 µs, baseline 123,177.2 µs, noise 1.2%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 89.26,
            "unit": "% of baseline",
            "extra": "head 8.1 µs, baseline 9.1 µs, noise 0.4%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 88.76,
            "unit": "% of baseline",
            "extra": "head 63.8 µs, baseline 71.9 µs, noise 0.2%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 95.68,
            "unit": "% of baseline",
            "extra": "head 1,266.2 µs, baseline 1,323.4 µs, noise 0.5%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 91.81,
            "unit": "% of baseline",
            "extra": "head 315.2 µs, baseline 343.3 µs, noise 0.3%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 90.5,
            "unit": "% of baseline",
            "extra": "head 3,031.8 µs, baseline 3,350.0 µs, noise 0.3%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 87.82,
            "unit": "% of baseline",
            "extra": "head 25,855.1 µs, baseline 29,442.5 µs, noise 0.2%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 90.67,
            "unit": "% of baseline",
            "extra": "head 0.5 µs, baseline 0.5 µs, noise 0.4%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 84.75,
            "unit": "% of baseline",
            "extra": "head 2.8 µs, baseline 3.3 µs, noise 0.9%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 84.37,
            "unit": "% of baseline",
            "extra": "head 27.9 µs, baseline 33.1 µs, noise 0.2%, AMD EPYC 9V74 80-Core Processor"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "368016594ce718726c26e45ef43927e702060e9e",
          "message": "Merge pull request #30 from thomasmatecki/space-schema\n\nGive each space a schema checked on INSERT",
          "timestamp": "2026-11-14T21:23:41-05:00",
          "tree_id": "0d68acbd250aacbb1d5b10a3c8b197b22a393daa",
          "url": "https://github.com/thomasmatecki/rump/commit/368016594ce718726c26e45ef43927e702060e9e"
        },
        "date": 1794709888479,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 76.03,
            "unit": "% of baseline",
            "extra": "head 4,310.0 µs, baseline 5,669.1 µs, noise 1.2%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 62.75,
            "unit": "% of baseline",
            "extra": "head 3,512.3 µs, baseline 5,596.8 µs, noise 2.0%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 36.91,
            "unit": "% of baseline",
            "extra": "head 458.2 µs, baseline 1,241.4 µs, noise 3.7%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 31.88,
            "unit": "% of baseline",
            "extra": "head 3,910.7 µs, baseline 12,267.9 µs, noise 8.0%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 30.57,
            "unit": "% of baseline",
            "extra": "head 39,558.4 µs, baseline 129,390.2 µs, noise 6.0%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 87.43,
            "unit": "% of baseline",
            "extra": "head 8.1 µs, baseline 9.3 µs, noise 0.0%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 86.02,
            "unit": "% of baseline",
            "extra": "head 63.7 µs, baseline 74.1 µs, noise 3.0%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 94.82,
            "unit": "% of baseline",
            "extra": "head 1,290.4 µs, baseline 1,360.9 µs, noise 5.7%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 108.1,
            "unit": "% of baseline",
            "extra": "head 367.1 µs, baseline 339.6 µs, noise 3.1%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 87.84,
            "unit": "% of baseline",
            "extra": "head 3,055.5 µs, baseline 3,478.3 µs, noise 1.8%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 87.08,
            "unit": "% of baseline",
            "extra": "head 26,773.0 µs, baseline 30,745.3 µs, noise 7.4%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 86.65,
            "unit": "% of baseline",
            "extra": "head 0.5 µs, baseline 0.6 µs, noise 6.5%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 77.34,
            "unit": "% of baseline",
            "extra": "head 2.7 µs, baseline 3.4 µs, noise 4.6%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 71.11,
            "unit": "% of baseline",
            "extra": "head 25.3 µs, baseline 35.6 µs, noise 13.3%, AMD EPYC 9V74 80-Core Processor"
          }
        ]
      },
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
          "id": "76f210bb6dcd7e7085895a7c844db34dd048fcf2",
          "message": "[ergonomics] Ignore and untrack .claude/ and CLAUDE.md\n\nClaude Code's instructions, project settings, local settings and skills\nstay in each checkout instead of the repository.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS",
          "timestamp": "2026-11-15T02:25:09Z",
          "tree_id": "eeabc732a9f1cc54da0c88c3174143cb926f161a",
          "url": "https://github.com/thomasmatecki/rump/commit/76f210bb6dcd7e7085895a7c844db34dd048fcf2"
        },
        "date": 1794710055963,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 76.59,
            "unit": "% of baseline",
            "extra": "head 5,319.0 µs, baseline 6,945.1 µs, noise 2.0%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 60.71,
            "unit": "% of baseline",
            "extra": "head 4,072.2 µs, baseline 6,707.3 µs, noise 0.5%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 45.12,
            "unit": "% of baseline",
            "extra": "head 693.1 µs, baseline 1,536.2 µs, noise 2.0%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 33.84,
            "unit": "% of baseline",
            "extra": "head 5,052.9 µs, baseline 14,932.6 µs, noise 2.5%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 32.91,
            "unit": "% of baseline",
            "extra": "head 51,957.7 µs, baseline 157,898.2 µs, noise 4.2%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 97.66,
            "unit": "% of baseline",
            "extra": "head 11.1 µs, baseline 11.4 µs, noise 5.1%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 89.31,
            "unit": "% of baseline",
            "extra": "head 136.8 µs, baseline 153.2 µs, noise 0.5%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 92.11,
            "unit": "% of baseline",
            "extra": "head 1,449.2 µs, baseline 1,573.3 µs, noise 0.1%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 95.34,
            "unit": "% of baseline",
            "extra": "head 450.6 µs, baseline 472.7 µs, noise 0.0%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 91.2,
            "unit": "% of baseline",
            "extra": "head 3,566.4 µs, baseline 3,910.3 µs, noise 0.2%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 87.17,
            "unit": "% of baseline",
            "extra": "head 30,309.1 µs, baseline 34,770.1 µs, noise 1.1%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 86.96,
            "unit": "% of baseline",
            "extra": "head 0.6 µs, baseline 0.7 µs, noise 0.2%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 81.72,
            "unit": "% of baseline",
            "extra": "head 3.4 µs, baseline 4.1 µs, noise 0.1%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 77.61,
            "unit": "% of baseline",
            "extra": "head 32.5 µs, baseline 41.9 µs, noise 0.1%, AMD EPYC 7763 64-Core Processor"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0b1aa02d27e99397c6765dedfd19e86b5a6fd4d1",
          "message": "Merge pull request #32 from thomasmatecki/describe\n\nDescribe",
          "timestamp": "2026-11-14T21:51:33-05:00",
          "tree_id": "b09473baf7841e5c85c22fe2b5c9cec02257ff14",
          "url": "https://github.com/thomasmatecki/rump/commit/0b1aa02d27e99397c6765dedfd19e86b5a6fd4d1"
        },
        "date": 1794711623433,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 78.12,
            "unit": "% of baseline",
            "extra": "head 5,391.5 µs, baseline 6,901.1 µs, noise 0.4%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 60.29,
            "unit": "% of baseline",
            "extra": "head 4,057.7 µs, baseline 6,730.6 µs, noise 1.8%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 37.18,
            "unit": "% of baseline",
            "extra": "head 570.6 µs, baseline 1,534.9 µs, noise 0.7%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 33.58,
            "unit": "% of baseline",
            "extra": "head 5,073.0 µs, baseline 15,108.1 µs, noise 4.1%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 33.37,
            "unit": "% of baseline",
            "extra": "head 52,776.0 µs, baseline 158,150.4 µs, noise 3.9%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 85.99,
            "unit": "% of baseline",
            "extra": "head 9.7 µs, baseline 11.2 µs, noise 4.9%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 90.67,
            "unit": "% of baseline",
            "extra": "head 138.6 µs, baseline 152.8 µs, noise 1.1%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 91.2,
            "unit": "% of baseline",
            "extra": "head 1,440.6 µs, baseline 1,579.6 µs, noise 0.3%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 96.76,
            "unit": "% of baseline",
            "extra": "head 451.9 µs, baseline 467.0 µs, noise 0.5%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 97.29,
            "unit": "% of baseline",
            "extra": "head 3,809.8 µs, baseline 3,916.1 µs, noise 0.1%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 86.47,
            "unit": "% of baseline",
            "extra": "head 30,167.0 µs, baseline 34,887.2 µs, noise 0.9%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 90.87,
            "unit": "% of baseline",
            "extra": "head 0.6 µs, baseline 0.7 µs, noise 0.4%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 76.02,
            "unit": "% of baseline",
            "extra": "head 3.6 µs, baseline 4.7 µs, noise 22.2%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 84.58,
            "unit": "% of baseline",
            "extra": "head 36.4 µs, baseline 43.0 µs, noise 5.6%, AMD EPYC 7763 64-Core Processor"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7de424cf11e19a2370a38454be390dfacd744c25",
          "message": "Merge pull request #33 from thomasmatecki/fix-repeated-terms\n\nFix repeated terms on one key; index field ids",
          "timestamp": "2026-11-15T12:03:10-05:00",
          "tree_id": "09e95948767a7fcd5a97430b010059edd3284be2",
          "url": "https://github.com/thomasmatecki/rump/commit/7de424cf11e19a2370a38454be390dfacd744c25"
        },
        "date": 1794762648070,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 73.76,
            "unit": "% of baseline",
            "extra": "head 4,113.9 µs, baseline 5,577.2 µs, noise 0.4%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 64.26,
            "unit": "% of baseline",
            "extra": "head 3,549.3 µs, baseline 5,523.4 µs, noise 2.3%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 35.96,
            "unit": "% of baseline",
            "extra": "head 442.9 µs, baseline 1,231.8 µs, noise 2.1%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 31.15,
            "unit": "% of baseline",
            "extra": "head 3,662.6 µs, baseline 11,756.2 µs, noise 0.6%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 28.68,
            "unit": "% of baseline",
            "extra": "head 35,410.3 µs, baseline 123,485.6 µs, noise 0.6%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 88.13,
            "unit": "% of baseline",
            "extra": "head 8.0 µs, baseline 9.1 µs, noise 0.1%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 87.34,
            "unit": "% of baseline",
            "extra": "head 63.6 µs, baseline 72.9 µs, noise 2.9%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 96.2,
            "unit": "% of baseline",
            "extra": "head 1,269.2 µs, baseline 1,319.4 µs, noise 0.3%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 48.93,
            "unit": "% of baseline",
            "extra": "head 164.9 µs, baseline 337.1 µs, noise 1.3%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 89.29,
            "unit": "% of baseline",
            "extra": "head 2,985.1 µs, baseline 3,343.4 µs, noise 0.3%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 86.86,
            "unit": "% of baseline",
            "extra": "head 25,565.7 µs, baseline 29,433.0 µs, noise 0.2%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 83.62,
            "unit": "% of baseline",
            "extra": "head 0.5 µs, baseline 0.5 µs, noise 1.6%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 74.84,
            "unit": "% of baseline",
            "extra": "head 2.5 µs, baseline 3.3 µs, noise 0.6%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 73.43,
            "unit": "% of baseline",
            "extra": "head 24.6 µs, baseline 33.5 µs, noise 1.1%, AMD EPYC 9V74 80-Core Processor"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "621069ad11e7f1458111e4a7281723eb31b90a08",
          "message": "Merge pull request #38 from thomasmatecki/merge-into-main\n\nMerge readability (#36, #37) into main",
          "timestamp": "2026-11-15T15:11:01-05:00",
          "tree_id": "ae0d8c8256974f66ed0e1226dd7696eb74915a42",
          "url": "https://github.com/thomasmatecki/rump/commit/621069ad11e7f1458111e4a7281723eb31b90a08"
        },
        "date": 1794773999166,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 71.73,
            "unit": "% of baseline",
            "extra": "head 4,894.1 µs, baseline 6,823.3 µs, noise 0.9%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 60.3,
            "unit": "% of baseline",
            "extra": "head 4,008.8 µs, baseline 6,647.6 µs, noise 0.1%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 28.05,
            "unit": "% of baseline",
            "extra": "head 427.7 µs, baseline 1,524.6 µs, noise 0.6%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 22.83,
            "unit": "% of baseline",
            "extra": "head 3,368.9 µs, baseline 14,757.9 µs, noise 1.2%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 20.37,
            "unit": "% of baseline",
            "extra": "head 31,741.2 µs, baseline 155,855.0 µs, noise 2.2%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 87.35,
            "unit": "% of baseline",
            "extra": "head 9.7 µs, baseline 11.1 µs, noise 0.1%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 90.36,
            "unit": "% of baseline",
            "extra": "head 138.4 µs, baseline 153.1 µs, noise 1.4%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 103.72,
            "unit": "% of baseline",
            "extra": "head 1,632.0 µs, baseline 1,573.4 µs, noise 0.2%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 83,
            "unit": "% of baseline",
            "extra": "head 389.4 µs, baseline 469.2 µs, noise 2.1%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 89.05,
            "unit": "% of baseline",
            "extra": "head 3,531.5 µs, baseline 3,966.0 µs, noise 3.5%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 87.04,
            "unit": "% of baseline",
            "extra": "head 29,947.9 µs, baseline 34,408.8 µs, noise 0.1%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 93.89,
            "unit": "% of baseline",
            "extra": "head 0.7 µs, baseline 0.7 µs, noise 0.4%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 78.26,
            "unit": "% of baseline",
            "extra": "head 3.3 µs, baseline 4.2 µs, noise 0.9%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 79.82,
            "unit": "% of baseline",
            "extra": "head 33.5 µs, baseline 42.0 µs, noise 0.3%, AMD EPYC 7763 64-Core Processor"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ddfe7cd4094f43d2b11a11c803eb1a55ddb50554",
          "message": "Merge pull request #39 from thomasmatecki/setup-instruction-counting\n\nSetup instruction counting",
          "timestamp": "2026-11-15T15:31:08-05:00",
          "tree_id": "083b65d0d5c43ba0d314aba75fc923526c385c1e",
          "url": "https://github.com/thomasmatecki/rump/commit/ddfe7cd4094f43d2b11a11c803eb1a55ddb50554"
        },
        "date": 1794775134566,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 69.24,
            "unit": "% of baseline",
            "extra": "head 3,027.9 µs, baseline 4,373.2 µs, noise 5.6%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 59.84,
            "unit": "% of baseline",
            "extra": "head 3,223.9 µs, baseline 5,387.4 µs, noise 1.2%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 28.95,
            "unit": "% of baseline",
            "extra": "head 281.0 µs, baseline 970.6 µs, noise 6.1%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 20.72,
            "unit": "% of baseline",
            "extra": "head 1,927.0 µs, baseline 9,300.0 µs, noise 0.0%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 18.79,
            "unit": "% of baseline",
            "extra": "head 17,621.9 µs, baseline 93,807.7 µs, noise 1.9%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 90.41,
            "unit": "% of baseline",
            "extra": "head 6.0 µs, baseline 6.7 µs, noise 1.1%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 90.14,
            "unit": "% of baseline",
            "extra": "head 48.5 µs, baseline 53.8 µs, noise 4.2%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 95.79,
            "unit": "% of baseline",
            "extra": "head 1,141.0 µs, baseline 1,191.2 µs, noise 2.0%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 83.32,
            "unit": "% of baseline",
            "extra": "head 262.9 µs, baseline 315.6 µs, noise 2.0%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 93.96,
            "unit": "% of baseline",
            "extra": "head 2,867.7 µs, baseline 3,052.1 µs, noise 0.7%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 90.07,
            "unit": "% of baseline",
            "extra": "head 24,330.1 µs, baseline 27,012.3 µs, noise 0.0%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 84.88,
            "unit": "% of baseline",
            "extra": "head 0.3 µs, baseline 0.4 µs, noise 1.2%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 87.1,
            "unit": "% of baseline",
            "extra": "head 2.0 µs, baseline 2.3 µs, noise 1.5%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 85.87,
            "unit": "% of baseline",
            "extra": "head 21.2 µs, baseline 24.7 µs, noise 6.6%, AMD EPYC 9V45 96-Core Processor"
          }
        ]
      },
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
          "id": "d2a7507e42a0c70ba788308fdcc715291a791988",
          "message": "Merge remote-tracking branch 'origin/main'",
          "timestamp": "2026-11-15T20:37:19Z",
          "tree_id": "22e776e8ac285d3b184f78c95c7c02de6cf357f3",
          "url": "https://github.com/thomasmatecki/rump/commit/d2a7507e42a0c70ba788308fdcc715291a791988"
        },
        "date": 1794775561958,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 71.98,
            "unit": "% of baseline",
            "extra": "head 3,976.7 µs, baseline 5,525.0 µs, noise 0.7%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 62.7,
            "unit": "% of baseline",
            "extra": "head 3,468.9 µs, baseline 5,532.7 µs, noise 0.8%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 28,
            "unit": "% of baseline",
            "extra": "head 341.3 µs, baseline 1,218.9 µs, noise 0.1%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 22.04,
            "unit": "% of baseline",
            "extra": "head 2,594.6 µs, baseline 11,773.5 µs, noise 2.1%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 19.33,
            "unit": "% of baseline",
            "extra": "head 24,170.7 µs, baseline 125,070.7 µs, noise 3.1%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 86.97,
            "unit": "% of baseline",
            "extra": "head 7.8 µs, baseline 9.0 µs, noise 0.3%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 91.19,
            "unit": "% of baseline",
            "extra": "head 66.0 µs, baseline 72.4 µs, noise 1.6%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 96.52,
            "unit": "% of baseline",
            "extra": "head 1,272.2 µs, baseline 1,318.0 µs, noise 0.0%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 51.48,
            "unit": "% of baseline",
            "extra": "head 175.0 µs, baseline 339.9 µs, noise 0.8%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 88.78,
            "unit": "% of baseline",
            "extra": "head 2,966.8 µs, baseline 3,341.8 µs, noise 0.4%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 86.92,
            "unit": "% of baseline",
            "extra": "head 25,738.4 µs, baseline 29,611.7 µs, noise 0.2%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 79.79,
            "unit": "% of baseline",
            "extra": "head 0.4 µs, baseline 0.5 µs, noise 2.1%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 76.71,
            "unit": "% of baseline",
            "extra": "head 2.6 µs, baseline 3.4 µs, noise 3.9%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 79.67,
            "unit": "% of baseline",
            "extra": "head 27.2 µs, baseline 34.1 µs, noise 1.8%, AMD EPYC 9V74 80-Core Processor"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7e87e32c574bb3684f8ae8b787d3c68c5be15036",
          "message": "Merge pull request #41 from thomasmatecki/index-doc-example",
          "timestamp": "2026-11-15T16:49:23-05:00",
          "tree_id": "0a139113360bf0d27cd2566d13d95f56445b9277",
          "url": "https://github.com/thomasmatecki/rump/commit/7e87e32c574bb3684f8ae8b787d3c68c5be15036"
        },
        "date": 1794779927784,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 71.02,
            "unit": "% of baseline",
            "extra": "head 4,004.9 µs, baseline 5,638.8 µs, noise 0.7%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "engine/match/10000",
            "value": 58.97,
            "unit": "% of baseline",
            "extra": "head 4,062.3 µs, baseline 6,888.5 µs, noise 3.4%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "insert/1000",
            "value": 28.72,
            "unit": "% of baseline",
            "extra": "head 361.9 µs, baseline 1,260.1 µs, noise 0.1%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "insert/10000",
            "value": 19.96,
            "unit": "% of baseline",
            "extra": "head 2,467.5 µs, baseline 12,361.2 µs, noise 6.0%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "insert/100000",
            "value": 18.45,
            "unit": "% of baseline",
            "extra": "head 22,989.5 µs, baseline 124,615.0 µs, noise 2.2%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 90.6,
            "unit": "% of baseline",
            "extra": "head 8.2 µs, baseline 9.1 µs, noise 0.0%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 91.74,
            "unit": "% of baseline",
            "extra": "head 129.9 µs, baseline 141.6 µs, noise 0.2%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 92.77,
            "unit": "% of baseline",
            "extra": "head 1,435.2 µs, baseline 1,547.1 µs, noise 1.7%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 86.81,
            "unit": "% of baseline",
            "extra": "head 402.7 µs, baseline 463.9 µs, noise 4.0%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 91.85,
            "unit": "% of baseline",
            "extra": "head 3,536.1 µs, baseline 3,849.7 µs, noise 1.6%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 89.91,
            "unit": "% of baseline",
            "extra": "head 30,422.0 µs, baseline 33,836.3 µs, noise 0.3%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 89.03,
            "unit": "% of baseline",
            "extra": "head 0.5 µs, baseline 0.5 µs, noise 1.3%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 84.86,
            "unit": "% of baseline",
            "extra": "head 2.7 µs, baseline 3.1 µs, noise 0.8%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 86.99,
            "unit": "% of baseline",
            "extra": "head 26.2 µs, baseline 30.1 µs, noise 0.3%, INTEL(R) XEON(R) PLATINUM 8573C"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e405478668c9d570a1d8a70068ad1ada046c478e",
          "message": "Merge pull request #42 from thomasmatecki/one-key-value",
          "timestamp": "2026-11-15T16:53:05-05:00",
          "tree_id": "e462b45ab515964d71aa16dba3cdaa3c9ea511e0",
          "url": "https://github.com/thomasmatecki/rump/commit/e405478668c9d570a1d8a70068ad1ada046c478e"
        },
        "date": 1794780048479,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 68.56,
            "unit": "% of baseline",
            "extra": "head 2,930.3 µs, baseline 4,273.9 µs, noise 0.0%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 56.48,
            "unit": "% of baseline",
            "extra": "head 2,943.4 µs, baseline 5,211.0 µs, noise 4.9%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 28.02,
            "unit": "% of baseline",
            "extra": "head 262.9 µs, baseline 938.2 µs, noise 4.9%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 21.59,
            "unit": "% of baseline",
            "extra": "head 1,923.2 µs, baseline 8,909.0 µs, noise 3.3%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 19.08,
            "unit": "% of baseline",
            "extra": "head 16,955.1 µs, baseline 88,858.3 µs, noise 2.3%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 93.29,
            "unit": "% of baseline",
            "extra": "head 5.8 µs, baseline 6.2 µs, noise 0.4%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 91.92,
            "unit": "% of baseline",
            "extra": "head 47.8 µs, baseline 52.0 µs, noise 4.1%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 96.89,
            "unit": "% of baseline",
            "extra": "head 1,084.3 µs, baseline 1,119.2 µs, noise 0.3%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 82.58,
            "unit": "% of baseline",
            "extra": "head 250.8 µs, baseline 303.7 µs, noise 3.5%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 91.77,
            "unit": "% of baseline",
            "extra": "head 2,676.8 µs, baseline 2,916.9 µs, noise 3.9%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 91.22,
            "unit": "% of baseline",
            "extra": "head 23,342.5 µs, baseline 25,590.2 µs, noise 0.6%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 85.61,
            "unit": "% of baseline",
            "extra": "head 0.3 µs, baseline 0.4 µs, noise 1.9%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 83.25,
            "unit": "% of baseline",
            "extra": "head 1.9 µs, baseline 2.3 µs, noise 2.1%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 86.33,
            "unit": "% of baseline",
            "extra": "head 20.0 µs, baseline 23.1 µs, noise 3.7%, AMD EPYC 9V45 96-Core Processor"
          }
        ]
      },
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
          "id": "00046bd828c6293f197faafe4f7330e02ef52e02",
          "message": "Fix doc-example walkthrough test after the KeyValue merge\n\nPR #41 added the test with OwnedKeyValue, which PR #42 removed; each\nbuilt on its own, but main failed to compile once both were merged.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS",
          "timestamp": "2026-11-16T01:29:53Z",
          "tree_id": "e84cb7826fa675193b39d67e3f1651c67cc2c072",
          "url": "https://github.com/thomasmatecki/rump/commit/00046bd828c6293f197faafe4f7330e02ef52e02"
        },
        "date": 1794793173747,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 71.82,
            "unit": "% of baseline",
            "extra": "head 2,948.3 µs, baseline 4,105.3 µs, noise 1.0%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 59.13,
            "unit": "% of baseline",
            "extra": "head 2,949.6 µs, baseline 4,988.0 µs, noise 0.0%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 28.55,
            "unit": "% of baseline",
            "extra": "head 255.9 µs, baseline 896.0 µs, noise 0.4%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 22.1,
            "unit": "% of baseline",
            "extra": "head 1,860.7 µs, baseline 8,418.1 µs, noise 2.0%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 19.54,
            "unit": "% of baseline",
            "extra": "head 16,776.1 µs, baseline 85,847.9 µs, noise 3.3%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 85.95,
            "unit": "% of baseline",
            "extra": "head 5.4 µs, baseline 6.3 µs, noise 2.5%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 87.94,
            "unit": "% of baseline",
            "extra": "head 44.6 µs, baseline 50.7 µs, noise 0.4%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 93.48,
            "unit": "% of baseline",
            "extra": "head 1,017.3 µs, baseline 1,088.2 µs, noise 0.1%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 85.53,
            "unit": "% of baseline",
            "extra": "head 249.4 µs, baseline 291.5 µs, noise 1.7%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 89.95,
            "unit": "% of baseline",
            "extra": "head 2,554.3 µs, baseline 2,839.7 µs, noise 1.2%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 87.19,
            "unit": "% of baseline",
            "extra": "head 22,066.8 µs, baseline 25,307.6 µs, noise 2.1%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 82.3,
            "unit": "% of baseline",
            "extra": "head 0.3 µs, baseline 0.4 µs, noise 0.0%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 81.69,
            "unit": "% of baseline",
            "extra": "head 1.8 µs, baseline 2.2 µs, noise 2.0%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 84.71,
            "unit": "% of baseline",
            "extra": "head 19.0 µs, baseline 22.5 µs, noise 0.2%, AMD EPYC 9V45 96-Core Processor"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "cddc2f6404867fdd50fac89ebae3eff3233947db",
          "message": "[ergonomics] Chart instruction changes in the Instructions run summary (#44)\n\nThe summary was raw gungraun output. It now opens with a mermaid bar\nchart of each benchmark's change against base, then a table of the\ncounts; the raw output, cache simulation included, is folded below.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS",
          "timestamp": "2026-11-15T22:03:11-05:00",
          "tree_id": "8c8a09029e8c084bb1a41d2bbe0f9d6f2f3b620c",
          "url": "https://github.com/thomasmatecki/rump/commit/cddc2f6404867fdd50fac89ebae3eff3233947db"
        },
        "date": 1794798763393,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 73.34,
            "unit": "% of baseline",
            "extra": "head 5,031.2 µs, baseline 6,860.2 µs, noise 0.2%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 60.1,
            "unit": "% of baseline",
            "extra": "head 3,999.8 µs, baseline 6,655.2 µs, noise 0.3%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 28.21,
            "unit": "% of baseline",
            "extra": "head 430.8 µs, baseline 1,527.2 µs, noise 1.1%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 23.06,
            "unit": "% of baseline",
            "extra": "head 3,378.8 µs, baseline 14,653.5 µs, noise 0.1%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 20.42,
            "unit": "% of baseline",
            "extra": "head 31,728.8 µs, baseline 155,380.7 µs, noise 3.1%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 82.13,
            "unit": "% of baseline",
            "extra": "head 9.2 µs, baseline 11.2 µs, noise 2.5%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 88.94,
            "unit": "% of baseline",
            "extra": "head 136.6 µs, baseline 153.6 µs, noise 0.0%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 92.26,
            "unit": "% of baseline",
            "extra": "head 1,451.2 µs, baseline 1,573.0 µs, noise 0.2%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 78.99,
            "unit": "% of baseline",
            "extra": "head 398.8 µs, baseline 504.8 µs, noise 17.0%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 88.44,
            "unit": "% of baseline",
            "extra": "head 3,468.0 µs, baseline 3,921.4 µs, noise 0.7%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 86.73,
            "unit": "% of baseline",
            "extra": "head 29,936.7 µs, baseline 34,517.1 µs, noise 0.3%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 79.56,
            "unit": "% of baseline",
            "extra": "head 0.5 µs, baseline 0.7 µs, noise 0.2%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 81.42,
            "unit": "% of baseline",
            "extra": "head 3.4 µs, baseline 4.1 µs, noise 0.5%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 91.84,
            "unit": "% of baseline",
            "extra": "head 38.7 µs, baseline 42.1 µs, noise 1.7%, AMD EPYC 7763 64-Core Processor"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b69897a1ab61ae6eba9f99ce0307e8b739bddecf",
          "message": "[ergonomics] Draw the instructions chart with horizontal bars (#45)\n\nSeventeen benchmark names crowd and tilt along a vertical chart's\nx-axis; horizontal bars give each its own line.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS",
          "timestamp": "2026-11-15T22:11:22-05:00",
          "tree_id": "cf8f5b82c86d1fceba46901215259c7dba6b2754",
          "url": "https://github.com/thomasmatecki/rump/commit/b69897a1ab61ae6eba9f99ce0307e8b739bddecf"
        },
        "date": 1794799262129,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 72.2,
            "unit": "% of baseline",
            "extra": "head 5,009.1 µs, baseline 6,937.6 µs, noise 1.0%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 59.35,
            "unit": "% of baseline",
            "extra": "head 3,998.4 µs, baseline 6,737.3 µs, noise 0.4%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 28.39,
            "unit": "% of baseline",
            "extra": "head 436.5 µs, baseline 1,537.3 µs, noise 1.2%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 22.95,
            "unit": "% of baseline",
            "extra": "head 3,411.1 µs, baseline 14,860.6 µs, noise 1.6%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 20.53,
            "unit": "% of baseline",
            "extra": "head 32,270.3 µs, baseline 157,173.5 µs, noise 1.6%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 84.43,
            "unit": "% of baseline",
            "extra": "head 9.4 µs, baseline 11.1 µs, noise 0.2%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 89.34,
            "unit": "% of baseline",
            "extra": "head 137.0 µs, baseline 153.4 µs, noise 0.7%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 90.93,
            "unit": "% of baseline",
            "extra": "head 1,452.0 µs, baseline 1,596.8 µs, noise 3.0%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 80.27,
            "unit": "% of baseline",
            "extra": "head 387.3 µs, baseline 482.4 µs, noise 7.4%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 87.9,
            "unit": "% of baseline",
            "extra": "head 3,450.3 µs, baseline 3,925.4 µs, noise 0.4%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 86.66,
            "unit": "% of baseline",
            "extra": "head 29,901.4 µs, baseline 34,504.4 µs, noise 0.2%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 81.2,
            "unit": "% of baseline",
            "extra": "head 0.6 µs, baseline 0.7 µs, noise 0.7%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 81.21,
            "unit": "% of baseline",
            "extra": "head 3.4 µs, baseline 4.1 µs, noise 0.5%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 75.33,
            "unit": "% of baseline",
            "extra": "head 34.4 µs, baseline 45.7 µs, noise 11.2%, AMD EPYC 7763 64-Core Processor"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "60b1cd0d66d8e6c3dca5562f511fe6f0051aab82",
          "message": "[readability] Rename PostingRef to PostingKeyRef (#46)\n\n* [readability] Rename PostingRef to PostingKeyRef; return postings as an iterator\n\nPostingRef read as a reference to a posting; it is a borrowed PostingKey,\nnamed like Value/ValueRef. push_postings filled an out-parameter; it is\nnow `postings`, an iterator KeyGroups::new extends from, and stays beside\n`post` since the two must build posting keys alike.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* [performance] Restore push_postings' loop\n\nReturning postings as an iterator that KeyGroups::new extended from\nadded instructions to every lookup: up to +2.9% on match_iter, constant\nper query and largest where queries look up more ordinals. Back to the\nloop that pushes; the PostingKeyRef rename stays.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS",
          "timestamp": "2026-11-15T23:09:57-05:00",
          "tree_id": "2a7cf4c3ae845b5d48c1ec36c517e2b841096df6",
          "url": "https://github.com/thomasmatecki/rump/commit/60b1cd0d66d8e6c3dca5562f511fe6f0051aab82"
        },
        "date": 1794802702934,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 69.26,
            "unit": "% of baseline",
            "extra": "head 3,527.8 µs, baseline 5,093.9 µs, noise 0.5%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "engine/match/10000",
            "value": 61.06,
            "unit": "% of baseline",
            "extra": "head 3,663.9 µs, baseline 6,000.8 µs, noise 0.7%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "insert/1000",
            "value": 28.6,
            "unit": "% of baseline",
            "extra": "head 328.3 µs, baseline 1,148.0 µs, noise 1.0%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "insert/10000",
            "value": 21.14,
            "unit": "% of baseline",
            "extra": "head 2,326.7 µs, baseline 11,004.3 µs, noise 1.4%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "insert/100000",
            "value": 19.55,
            "unit": "% of baseline",
            "extra": "head 22,452.0 µs, baseline 114,860.2 µs, noise 2.6%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 86.37,
            "unit": "% of baseline",
            "extra": "head 7.2 µs, baseline 8.3 µs, noise 0.8%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 91.25,
            "unit": "% of baseline",
            "extra": "head 109.3 µs, baseline 119.7 µs, noise 0.1%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 89.87,
            "unit": "% of baseline",
            "extra": "head 1,263.6 µs, baseline 1,406.1 µs, noise 0.6%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 94.15,
            "unit": "% of baseline",
            "extra": "head 373.6 µs, baseline 396.8 µs, noise 1.6%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 93.59,
            "unit": "% of baseline",
            "extra": "head 3,219.2 µs, baseline 3,439.7 µs, noise 0.1%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 90.71,
            "unit": "% of baseline",
            "extra": "head 27,555.4 µs, baseline 30,376.5 µs, noise 0.0%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 95.8,
            "unit": "% of baseline",
            "extra": "head 0.4 µs, baseline 0.5 µs, noise 0.1%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 89.04,
            "unit": "% of baseline",
            "extra": "head 2.4 µs, baseline 2.7 µs, noise 0.6%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 92.26,
            "unit": "% of baseline",
            "extra": "head 25.4 µs, baseline 27.6 µs, noise 1.8%, Intel(R) Xeon(R) 6975P-C"
          }
        ]
      },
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
          "id": "8f6624b9a3eca392f87ead4d253f12bb61338216",
          "message": "Bump wiki: PERFORMANCE-PLAN and #48 in ISSUES\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS",
          "timestamp": "2026-11-16T19:36:55Z",
          "tree_id": "037e2132636b00e65f23ad4b31d97dfa85ecabb8",
          "url": "https://github.com/thomasmatecki/rump/commit/8f6624b9a3eca392f87ead4d253f12bb61338216"
        },
        "date": 1794858396037,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 70.61,
            "unit": "% of baseline",
            "extra": "head 4,987.0 µs, baseline 7,062.4 µs, noise 2.9%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 59.31,
            "unit": "% of baseline",
            "extra": "head 4,104.3 µs, baseline 6,919.7 µs, noise 0.8%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 28.4,
            "unit": "% of baseline",
            "extra": "head 433.5 µs, baseline 1,526.6 µs, noise 0.3%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 22.9,
            "unit": "% of baseline",
            "extra": "head 3,374.4 µs, baseline 14,737.4 µs, noise 1.4%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 20.27,
            "unit": "% of baseline",
            "extra": "head 31,803.0 µs, baseline 156,873.3 µs, noise 5.3%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 88.46,
            "unit": "% of baseline",
            "extra": "head 10.1 µs, baseline 11.4 µs, noise 1.7%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 90.36,
            "unit": "% of baseline",
            "extra": "head 139.6 µs, baseline 154.5 µs, noise 0.2%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 86.22,
            "unit": "% of baseline",
            "extra": "head 1,463.3 µs, baseline 1,697.2 µs, noise 12.6%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 83.88,
            "unit": "% of baseline",
            "extra": "head 395.7 µs, baseline 471.7 µs, noise 0.3%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 89.36,
            "unit": "% of baseline",
            "extra": "head 3,548.6 µs, baseline 3,971.0 µs, noise 1.5%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 87.88,
            "unit": "% of baseline",
            "extra": "head 30,699.8 µs, baseline 34,931.8 µs, noise 0.9%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 91.65,
            "unit": "% of baseline",
            "extra": "head 0.6 µs, baseline 0.7 µs, noise 4.1%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 81.1,
            "unit": "% of baseline",
            "extra": "head 3.4 µs, baseline 4.2 µs, noise 0.7%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 84.25,
            "unit": "% of baseline",
            "extra": "head 36.3 µs, baseline 43.1 µs, noise 2.1%, AMD EPYC 7763 64-Core Processor"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4a0e78aa932a992ba3ae4df2d68919f90a4b33b6",
          "message": "Range predicates: ordering comparisons as blocks of integers (#4) (#47)\n\n* [readability] Rename PostingRef to PostingKeyRef; return postings as an iterator\n\nPostingRef read as a reference to a posting; it is a borrowed PostingKey,\nnamed like Value/ValueRef. push_postings filled an out-parameter; it is\nnow `postings`, an iterator KeyGroups::new extends from, and stays beside\n`post` since the two must build posting keys alike.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* [performance] Restore push_postings' loop\n\nReturning postings as an iterator that KeyGroups::new extended from\nadded instructions to every lookup: up to +2.9% on match_iter, constant\nper query and largest where queries look up more ordinals. Back to the\nloop that pushes; the PostingKeyRef rename stays.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* Parse ordering comparisons into integer ranges\n\n`<`, `<=`, `>` and `>=` compare a field with an integer, on either side,\nand become membership in a closed range: `age > 20` is\n`age ∈ [21, MAX]`. A Term's set is now its values plus integer ranges,\nand simplify's rules work on both: exclusions union, an `∈` set loses\nwhat a `∉` on its key excludes, and implied terms drop. `∈` terms on one\nkey still aren't intersected, since a multi-valued field may satisfy\neach with a different value.\n\nComparing a string is ExprError::OrderedString. The engine rejects\nranges until the index posts them, in the next commit.\n\nPart of #4.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* Index ranges as blocks of integers\n\nA range posts as the aligned blocks that tile it, each like a value:\nunder a new `shift` in PostingKey, with the integer itself at shift 0\nand the block's prefix above. Shifts step by 4, so a range takes at most\n~480 blocks and a query value at most 16 more lookups, made only for\nintegers on keys that have blocks (a per-key shift mask). Indexes\nwithout ranges skip the mask.\n\nThe ordinal narrows to u16 so the shift fits and PostingKey stays 32\nbytes with a FieldId key; normalization now rejects more than 65,536\n`∈` terms on one key instead of the index panicking.\n\nThe engine no longer rejects ranges. The wiki's RANGE-PREDICATES page\ntraces an example, checked by conjunction_index_range_walkthrough.\n\nFixes #4\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* rename\n\n* more docs\n\n* refactor",
          "timestamp": "2026-11-17T22:50:07-05:00",
          "tree_id": "ae33ce60e0c9389fbfb4033ef0a6455d61dd1669",
          "url": "https://github.com/thomasmatecki/rump/commit/4a0e78aa932a992ba3ae4df2d68919f90a4b33b6"
        },
        "date": 1794974308969,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 72.81,
            "unit": "% of baseline",
            "extra": "head 3,737.9 µs, baseline 5,133.5 µs, noise 0.6%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "engine/match/10000",
            "value": 60.08,
            "unit": "% of baseline",
            "extra": "head 3,629.6 µs, baseline 6,040.8 µs, noise 0.8%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "insert/1000",
            "value": 34.43,
            "unit": "% of baseline",
            "extra": "head 396.4 µs, baseline 1,151.1 µs, noise 0.7%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "insert/10000",
            "value": 29.2,
            "unit": "% of baseline",
            "extra": "head 3,230.6 µs, baseline 11,064.3 µs, noise 0.8%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "insert/100000",
            "value": 29.27,
            "unit": "% of baseline",
            "extra": "head 33,894.8 µs, baseline 115,816.3 µs, noise 1.5%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 84.79,
            "unit": "% of baseline",
            "extra": "head 7.2 µs, baseline 8.5 µs, noise 2.6%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 90.26,
            "unit": "% of baseline",
            "extra": "head 108.9 µs, baseline 120.6 µs, noise 3.0%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 92.44,
            "unit": "% of baseline",
            "extra": "head 1,299.3 µs, baseline 1,405.6 µs, noise 1.0%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 90.6,
            "unit": "% of baseline",
            "extra": "head 358.4 µs, baseline 395.5 µs, noise 0.5%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 92.35,
            "unit": "% of baseline",
            "extra": "head 3,162.6 µs, baseline 3,424.5 µs, noise 0.1%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 89.41,
            "unit": "% of baseline",
            "extra": "head 27,237.9 µs, baseline 30,463.0 µs, noise 0.2%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 83.48,
            "unit": "% of baseline",
            "extra": "head 0.4 µs, baseline 0.5 µs, noise 0.4%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 79.89,
            "unit": "% of baseline",
            "extra": "head 2.1 µs, baseline 2.7 µs, noise 0.4%, Intel(R) Xeon(R) 6975P-C"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 80.89,
            "unit": "% of baseline",
            "extra": "head 21.8 µs, baseline 26.9 µs, noise 1.0%, Intel(R) Xeon(R) 6975P-C"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "44931c8078f9f21b59559c37b0055fc7c685ba7b",
          "message": "Setup Flatbuffers (#49)\n\n* Setup Flatbuffers\n\n* encode/decode\n\n* encode/decode\n\n* Response\n\n* hellow and welcome",
          "timestamp": "2026-11-18T22:34:32-05:00",
          "tree_id": "bcaf379da6b934fa6fe8ff3d58f9ccb92519cb5b",
          "url": "https://github.com/thomasmatecki/rump/commit/44931c8078f9f21b59559c37b0055fc7c685ba7b"
        },
        "date": 1795059776962,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 76.44,
            "unit": "% of baseline",
            "extra": "head 4,228.5 µs, baseline 5,531.6 µs, noise 0.5%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 63,
            "unit": "% of baseline",
            "extra": "head 3,458.5 µs, baseline 5,490.2 µs, noise 0.4%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 34.11,
            "unit": "% of baseline",
            "extra": "head 416.0 µs, baseline 1,219.5 µs, noise 0.5%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 29.23,
            "unit": "% of baseline",
            "extra": "head 3,472.1 µs, baseline 11,878.4 µs, noise 3.2%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 28.48,
            "unit": "% of baseline",
            "extra": "head 34,452.6 µs, baseline 120,973.1 µs, noise 0.3%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 89.29,
            "unit": "% of baseline",
            "extra": "head 8.1 µs, baseline 9.1 µs, noise 2.1%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 86.56,
            "unit": "% of baseline",
            "extra": "head 62.8 µs, baseline 72.5 µs, noise 0.9%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 95.81,
            "unit": "% of baseline",
            "extra": "head 1,263.5 µs, baseline 1,318.7 µs, noise 0.3%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 59.22,
            "unit": "% of baseline",
            "extra": "head 199.2 µs, baseline 336.4 µs, noise 1.5%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 87.18,
            "unit": "% of baseline",
            "extra": "head 2,918.9 µs, baseline 3,348.1 µs, noise 0.5%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 85.89,
            "unit": "% of baseline",
            "extra": "head 25,330.4 µs, baseline 29,490.5 µs, noise 0.3%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 75.1,
            "unit": "% of baseline",
            "extra": "head 0.4 µs, baseline 0.5 µs, noise 0.3%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 71.26,
            "unit": "% of baseline",
            "extra": "head 2.4 µs, baseline 3.3 µs, noise 0.4%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 74.21,
            "unit": "% of baseline",
            "extra": "head 24.8 µs, baseline 33.4 µs, noise 2.0%, AMD EPYC 9V74 80-Core Processor"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a5bff32fb08fcb8d4ea81df6ac4d100055f44126",
          "message": "Setup initial tokio stack (#55)",
          "timestamp": "2026-11-19T21:43:47-05:00",
          "tree_id": "435ddd92f5b7beef24b66ca87bca5bf56f3d6bd2",
          "url": "https://github.com/thomasmatecki/rump/commit/a5bff32fb08fcb8d4ea81df6ac4d100055f44126"
        },
        "date": 1795143083012,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 72.49,
            "unit": "% of baseline",
            "extra": "head 2,963.4 µs, baseline 4,088.1 µs, noise 0.5%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 59.73,
            "unit": "% of baseline",
            "extra": "head 2,991.7 µs, baseline 5,008.6 µs, noise 0.6%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 33.73,
            "unit": "% of baseline",
            "extra": "head 305.2 µs, baseline 904.7 µs, noise 0.9%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 29.88,
            "unit": "% of baseline",
            "extra": "head 2,539.7 µs, baseline 8,500.9 µs, noise 2.0%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 30.35,
            "unit": "% of baseline",
            "extra": "head 26,854.3 µs, baseline 88,482.8 µs, noise 1.5%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 85.59,
            "unit": "% of baseline",
            "extra": "head 5.3 µs, baseline 6.2 µs, noise 0.4%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 88.44,
            "unit": "% of baseline",
            "extra": "head 45.2 µs, baseline 51.1 µs, noise 0.4%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 95.57,
            "unit": "% of baseline",
            "extra": "head 1,046.2 µs, baseline 1,094.6 µs, noise 0.1%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 88.5,
            "unit": "% of baseline",
            "extra": "head 257.0 µs, baseline 290.4 µs, noise 0.3%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 91.48,
            "unit": "% of baseline",
            "extra": "head 2,606.6 µs, baseline 2,849.5 µs, noise 0.4%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 89.43,
            "unit": "% of baseline",
            "extra": "head 22,597.3 µs, baseline 25,268.8 µs, noise 1.2%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 73.38,
            "unit": "% of baseline",
            "extra": "head 0.3 µs, baseline 0.4 µs, noise 0.5%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 71.15,
            "unit": "% of baseline",
            "extra": "head 1.5 µs, baseline 2.2 µs, noise 1.0%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 80.11,
            "unit": "% of baseline",
            "extra": "head 17.8 µs, baseline 22.2 µs, noise 0.3%, AMD EPYC 9V45 96-Core Processor"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b530587ce7359a93c6009378b0f7040ac928ed91",
          "message": "Client readline (#61)\n\n* Setup initial tokio stack\n\n* Nice terminal",
          "timestamp": "2026-11-19T21:57:23-05:00",
          "tree_id": "951ad22f573378202bd6cfa028f425a314613561",
          "url": "https://github.com/thomasmatecki/rump/commit/b530587ce7359a93c6009378b0f7040ac928ed91"
        },
        "date": 1795143910088,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 73.19,
            "unit": "% of baseline",
            "extra": "head 3,124.7 µs, baseline 4,269.3 µs, noise 1.3%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 57.31,
            "unit": "% of baseline",
            "extra": "head 3,016.2 µs, baseline 5,262.7 µs, noise 1.8%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 34.5,
            "unit": "% of baseline",
            "extra": "head 326.3 µs, baseline 945.8 µs, noise 0.0%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 29.22,
            "unit": "% of baseline",
            "extra": "head 2,639.5 µs, baseline 9,032.9 µs, noise 1.8%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 28.89,
            "unit": "% of baseline",
            "extra": "head 27,433.4 µs, baseline 94,944.6 µs, noise 1.1%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 88.71,
            "unit": "% of baseline",
            "extra": "head 5.8 µs, baseline 6.5 µs, noise 1.0%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 87.12,
            "unit": "% of baseline",
            "extra": "head 47.1 µs, baseline 54.0 µs, noise 0.7%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 93.59,
            "unit": "% of baseline",
            "extra": "head 1,092.4 µs, baseline 1,167.2 µs, noise 1.4%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 86.31,
            "unit": "% of baseline",
            "extra": "head 262.8 µs, baseline 304.5 µs, noise 0.2%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 87.78,
            "unit": "% of baseline",
            "extra": "head 2,628.1 µs, baseline 2,993.9 µs, noise 2.1%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 88.24,
            "unit": "% of baseline",
            "extra": "head 23,748.7 µs, baseline 26,913.2 µs, noise 0.2%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 87.64,
            "unit": "% of baseline",
            "extra": "head 0.3 µs, baseline 0.4 µs, noise 0.7%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 83.84,
            "unit": "% of baseline",
            "extra": "head 1.9 µs, baseline 2.3 µs, noise 0.7%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 82.86,
            "unit": "% of baseline",
            "extra": "head 19.5 µs, baseline 23.6 µs, noise 1.8%, AMD EPYC 9V45 96-Core Processor"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8be6f23e334282979d00fbd131651dab2640652b",
          "message": "tracing (#63)\n\n* tracing\n\n* [ergonomics] Spell command keywords from the lexer's table\n\nCommand::keyword and Tab completion each kept their own list of keywords,\nand completion's had drifted: it lacked DESCRIBE. Both now read\nlexer::COMMAND_KEYWORDS, the table the parser lexes with, and a test checks\nthat each command's text starts with its keyword and that each keyword\nlexes and prints as itself.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* Bump wiki: ADDING-A-COMMAND\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* Log the space sessions start in when the server starts\n\nThe registry logs a space's first open, and the server opens the default\nspace at startup rather than at the first connection, so the log says\nwhich space is in use before any client connects.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* [ergonomics] Add --log-stdout to copy log lines to stdout\n\nFor tools that only show stdout. Logs still go to stderr; colors only\nwhen both are terminals.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* [ergonomics] Log the build, settings and log filter at startup\n\nThe server logs `starting` with its version, debug or release build and\nthe protocol versions it accepts; `listening` adds the worker thread\ncount and the largest message accepted; `space opened` names the engine\n(a new `Engine::NAME`). Logging setup logs the filter in force and where\nit came from: --log-level, RUST_LOG or the default.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* [ergonomics] Drop the client's logging flags; list levels in --log-level\n\nThe client logs nothing of its own, only core::repl's warning that\nhistory wasn't saved, so --log-level, --log-format and --log-stdout did\nnothing useful there. It logs warnings, and RUST_LOG still applies. The\nserver's --log-level help now lists the levels it takes.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* more logging",
          "timestamp": "2026-11-21T11:29:42-05:00",
          "tree_id": "12769290f782f138a5bf542db4200447b71886f8",
          "url": "https://github.com/thomasmatecki/rump/commit/8be6f23e334282979d00fbd131651dab2640652b"
        },
        "date": 1795279120361,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 75.95,
            "unit": "% of baseline",
            "extra": "head 4,211.6 µs, baseline 5,545.6 µs, noise 0.3%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 63.74,
            "unit": "% of baseline",
            "extra": "head 3,515.8 µs, baseline 5,515.5 µs, noise 0.4%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 33.37,
            "unit": "% of baseline",
            "extra": "head 410.7 µs, baseline 1,230.8 µs, noise 1.4%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 29.48,
            "unit": "% of baseline",
            "extra": "head 3,504.3 µs, baseline 11,887.0 µs, noise 1.2%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 29.23,
            "unit": "% of baseline",
            "extra": "head 36,074.2 µs, baseline 123,405.0 µs, noise 0.4%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 87.1,
            "unit": "% of baseline",
            "extra": "head 8.0 µs, baseline 9.2 µs, noise 0.7%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 97.34,
            "unit": "% of baseline",
            "extra": "head 82.9 µs, baseline 85.1 µs, noise 5.3%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 98.58,
            "unit": "% of baseline",
            "extra": "head 1,300.3 µs, baseline 1,319.0 µs, noise 0.1%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 80.09,
            "unit": "% of baseline",
            "extra": "head 274.7 µs, baseline 343.0 µs, noise 3.0%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 89.75,
            "unit": "% of baseline",
            "extra": "head 3,001.0 µs, baseline 3,343.6 µs, noise 0.0%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 88.34,
            "unit": "% of baseline",
            "extra": "head 26,019.2 µs, baseline 29,453.4 µs, noise 0.6%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 83.79,
            "unit": "% of baseline",
            "extra": "head 0.5 µs, baseline 0.5 µs, noise 0.5%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 76.61,
            "unit": "% of baseline",
            "extra": "head 2.5 µs, baseline 3.3 µs, noise 0.3%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 79.25,
            "unit": "% of baseline",
            "extra": "head 26.3 µs, baseline 33.2 µs, noise 0.7%, AMD EPYC 9V74 80-Core Processor"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e6b77b7615c31b3acbc5b071b584e739fbb02b7d",
          "message": "[readability] Index looked up by its own key type; FieldId-keyed tests (#66)\n\n* [readability] Drop the String default from DisjunctiveNormalForm and Conjunction\n\nThey exist after normalization, which the server only runs on FieldId\nkeys, so no default matched real use. Tests that skip schema resolution\nnow say Conjunction<String>. The parsed-expression types (BooleanExpr,\nExprBuilder, Op, Term) keep the default: the parser and wire::decode\nproduce String keys.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* [readability] Key the index tests by FieldId, as the engine keys the index\n\nThe engine, the benches and tests/alloc.rs all use\nConjunctionIndex<FieldId>; the unit tests used String keys, so they\nhashed a different key and built a different PostingKey than anything\nthat ships. Fields are now named constants (AGE, STATE, …) numbered in\nname order, so the doc-example table's rows still sort as documented.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* [readability] Look up the index by its own key type, dropping Borrow<Q>\n\nmatch_iter, KeyGroups::new, MatchIter::new, push_postings and\nPostingKeyRef took any Q the key borrowed as, so a String index could be\nqueried by &str. No caller did: the engine, the benches and the tests all\nquery with the index's own key. Equivalent now compares keys directly.\n\nRun match_iter's benches on the PR: this is its lookup path.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS",
          "timestamp": "2026-11-21T12:20:21-05:00",
          "tree_id": "17804c386cf6c42872b9da488c28cd70f97d2244",
          "url": "https://github.com/thomasmatecki/rump/commit/e6b77b7615c31b3acbc5b071b584e739fbb02b7d"
        },
        "date": 1795282096312,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 75.09,
            "unit": "% of baseline",
            "extra": "head 3,328.4 µs, baseline 4,432.3 µs, noise 0.4%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 61.31,
            "unit": "% of baseline",
            "extra": "head 3,295.6 µs, baseline 5,375.2 µs, noise 0.3%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 35.22,
            "unit": "% of baseline",
            "extra": "head 341.3 µs, baseline 969.0 µs, noise 0.4%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 31.08,
            "unit": "% of baseline",
            "extra": "head 2,831.3 µs, baseline 9,109.9 µs, noise 1.3%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 31.49,
            "unit": "% of baseline",
            "extra": "head 29,212.2 µs, baseline 92,768.5 µs, noise 0.9%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 88.36,
            "unit": "% of baseline",
            "extra": "head 5.9 µs, baseline 6.7 µs, noise 3.4%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 87.87,
            "unit": "% of baseline",
            "extra": "head 48.7 µs, baseline 55.4 µs, noise 1.6%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 100.22,
            "unit": "% of baseline",
            "extra": "head 1,148.9 µs, baseline 1,146.4 µs, noise 8.3%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 83.4,
            "unit": "% of baseline",
            "extra": "head 268.0 µs, baseline 321.3 µs, noise 3.7%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 88.7,
            "unit": "% of baseline",
            "extra": "head 2,745.1 µs, baseline 3,094.8 µs, noise 2.3%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 92.84,
            "unit": "% of baseline",
            "extra": "head 24,798.4 µs, baseline 26,710.5 µs, noise 7.7%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 85.87,
            "unit": "% of baseline",
            "extra": "head 0.4 µs, baseline 0.4 µs, noise 3.1%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 81.86,
            "unit": "% of baseline",
            "extra": "head 2.0 µs, baseline 2.4 µs, noise 0.4%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 86.61,
            "unit": "% of baseline",
            "extra": "head 20.8 µs, baseline 24.0 µs, noise 0.1%, AMD EPYC 9V45 96-Core Processor"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c58b0e4572589c77d2f9bc7499b3828abb0e078a",
          "message": "[performance] Release the engine's lock before a MATCH reply is encoded (#57) (#64)\n\n* [performance] Release the engine's lock before a MATCH reply is encoded\n\nDnfEngine stores documents in a boxcar::Vec outside its RwLock. Pushes\nnever move existing elements, so a match's &Documents stay valid without\nthe lock: match_ holds the read lock only while it matches, and returns\nplain references again instead of taking a callback. An INSERT no longer\nwaits for in-flight replies to be encoded, and MATCHes queued behind it\nno longer wait for them either.\n\nAn insert pushes its document before taking the write lock; no match\nsees it until a conjunction points at it, which happens under the lock.\n\nFixes #57\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* [readability] Say why DnfEngine's documents are a boxcar::Vec\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS",
          "timestamp": "2026-11-21T12:42:29-05:00",
          "tree_id": "2d0b9621c532f1e23ae565aae9fb03396f7cfe66",
          "url": "https://github.com/thomasmatecki/rump/commit/c58b0e4572589c77d2f9bc7499b3828abb0e078a"
        },
        "date": 1795283481104,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 73.86,
            "unit": "% of baseline",
            "extra": "head 4,140.7 µs, baseline 5,606.5 µs, noise 1.0%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 61.53,
            "unit": "% of baseline",
            "extra": "head 3,535.7 µs, baseline 5,746.6 µs, noise 2.3%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 34.35,
            "unit": "% of baseline",
            "extra": "head 421.1 µs, baseline 1,225.7 µs, noise 0.5%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 27.63,
            "unit": "% of baseline",
            "extra": "head 3,499.3 µs, baseline 12,662.8 µs, noise 4.7%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 27.03,
            "unit": "% of baseline",
            "extra": "head 36,635.5 µs, baseline 135,555.3 µs, noise 9.7%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 95.39,
            "unit": "% of baseline",
            "extra": "head 8.6 µs, baseline 9.0 µs, noise 0.0%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 99.35,
            "unit": "% of baseline",
            "extra": "head 71.9 µs, baseline 72.4 µs, noise 0.0%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 95.68,
            "unit": "% of baseline",
            "extra": "head 1,261.7 µs, baseline 1,318.8 µs, noise 0.3%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 79.54,
            "unit": "% of baseline",
            "extra": "head 268.3 µs, baseline 337.3 µs, noise 3.6%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 87.85,
            "unit": "% of baseline",
            "extra": "head 2,939.9 µs, baseline 3,346.4 µs, noise 0.1%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 85.99,
            "unit": "% of baseline",
            "extra": "head 25,433.6 µs, baseline 29,576.2 µs, noise 0.3%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 77.96,
            "unit": "% of baseline",
            "extra": "head 0.4 µs, baseline 0.5 µs, noise 0.8%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 74.1,
            "unit": "% of baseline",
            "extra": "head 2.5 µs, baseline 3.3 µs, noise 2.0%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 74.7,
            "unit": "% of baseline",
            "extra": "head 24.8 µs, baseline 33.2 µs, noise 0.2%, AMD EPYC 9V74 80-Core Processor"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "bb51705c25850c1953fff1cbb05a2adf6ff38333",
          "message": "Client: check it prints what the console prints (#19); name the space in its prompt (#68)\n\n* Check that the client prints what the console prints\n\nThe last check #19 asked for: the same sessions run through the client\nagainst a live server and through the server's console print the same\nreplies, prompts aside. The client's piped loop is now\nclient::run_piped, so a test can give it its own input and output; run\nuses it for piped stdin. A client with no server to reach fails with\nConnectionRefused.\n\nThe rest of #19 landed in #55 and #61, with FlatBuffers frames in place\nof rkyv, --addr in place of --connect, and a one-thread tokio runtime in\nplace of a blocking socket.\n\nFixes #19\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* [ergonomics] Name the session's space in the client's prompt\n\nThe server now sends the space a session starts in as Welcome.space, a\nnew field at the end of the table, and the client's prompt reads\n`default@127.0.0.1:5311> `, like the console's `default> `. The server\ncreates the session before the handshake so the name comes from it. A\nserver older than the field sends no space, and the client falls back\nto the `<addr>> ` prompt.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* [readability] Run the REPL against a Shell, not a pair of closures\n\nThe client's prompt now reads the connection's space on each line\ninstead of a copy taken at connect, so a reply that moves the session to\nanother space only needs to update `Connection::space`.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* [readability] Run the client's handshake as a method of Connection\n\n`Connection::connect` builds the connection and has it run the handshake,\nwhich sets its version and space; `Connection::open` and the free\n`handshake` go.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* [ergonomics] Keep console history only with --console-history\n\nThe server's console no longer reads or writes `~/.rump_history` unless\nasked; up-arrow still recalls the current run's lines. The client keeps\nits history as before.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* [readability] Split the client into a module: Client, Connection, Printed\n\n`mod.rs` keeps the entry points and helpers; the REPL's `Client` goes in\n`shell.rs` (a `client/client.rs` trips clippy's `module_inception`),\n`Connection` and its handshake tests in `connection.rs`, and the reply\nprinting in `printed.rs`.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS",
          "timestamp": "2026-11-21T17:53:13-05:00",
          "tree_id": "95fe56cc93ccc0ffb4f2c42f49fa4fc10e8a1950",
          "url": "https://github.com/thomasmatecki/rump/commit/bb51705c25850c1953fff1cbb05a2adf6ff38333"
        },
        "date": 1795302190717,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 76.82,
            "unit": "% of baseline",
            "extra": "head 5,211.5 µs, baseline 6,784.2 µs, noise 0.6%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 61.71,
            "unit": "% of baseline",
            "extra": "head 4,113.6 µs, baseline 6,666.4 µs, noise 0.1%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 30.63,
            "unit": "% of baseline",
            "extra": "head 497.5 µs, baseline 1,624.1 µs, noise 12.3%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 28.07,
            "unit": "% of baseline",
            "extra": "head 4,178.8 µs, baseline 14,889.0 µs, noise 1.6%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 26.17,
            "unit": "% of baseline",
            "extra": "head 41,738.6 µs, baseline 159,511.3 µs, noise 4.3%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 92.04,
            "unit": "% of baseline",
            "extra": "head 10.3 µs, baseline 11.2 µs, noise 2.3%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 85.27,
            "unit": "% of baseline",
            "extra": "head 136.7 µs, baseline 160.4 µs, noise 10.1%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 91.75,
            "unit": "% of baseline",
            "extra": "head 1,449.4 µs, baseline 1,579.8 µs, noise 0.6%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 84.47,
            "unit": "% of baseline",
            "extra": "head 392.6 µs, baseline 464.9 µs, noise 0.1%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 87.33,
            "unit": "% of baseline",
            "extra": "head 3,413.7 µs, baseline 3,909.1 µs, noise 0.4%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 85.46,
            "unit": "% of baseline",
            "extra": "head 29,499.8 µs, baseline 34,519.5 µs, noise 0.2%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 78.95,
            "unit": "% of baseline",
            "extra": "head 0.5 µs, baseline 0.7 µs, noise 1.4%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 71.15,
            "unit": "% of baseline",
            "extra": "head 3.0 µs, baseline 4.2 µs, noise 0.2%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 71.83,
            "unit": "% of baseline",
            "extra": "head 30.2 µs, baseline 42.1 µs, noise 0.5%, AMD EPYC 7763 64-Core Processor"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d7994705232b4d2ba89479c8e6c279676473b9ed",
          "message": "[performance] Borrow the session's space instead of cloning its Arc (#69)\n\nSession::execute cloned self.space for every command but a DESCRIBE of\nanother space, then dropped it: an atomic increment and decrement on a\nrefcount shared by every connection to the space, so its cache line\nbounces between cores under load. The session already holds the Arc for\nits whole life, so run the command through a borrow instead. DESCRIBE of\nanother space still uses the Arc the registry hands back.\n\nFixes #60\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS",
          "timestamp": "2026-11-21T18:00:34-05:00",
          "tree_id": "50a992362ea3803d08db390f6674febade0ef00a",
          "url": "https://github.com/thomasmatecki/rump/commit/d7994705232b4d2ba89479c8e6c279676473b9ed"
        },
        "date": 1795302640282,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 75.02,
            "unit": "% of baseline",
            "extra": "head 5,160.8 µs, baseline 6,879.6 µs, noise 0.3%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 60.99,
            "unit": "% of baseline",
            "extra": "head 4,168.1 µs, baseline 6,834.2 µs, noise 2.1%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 32.17,
            "unit": "% of baseline",
            "extra": "head 499.5 µs, baseline 1,552.8 µs, noise 1.0%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 27.81,
            "unit": "% of baseline",
            "extra": "head 4,258.3 µs, baseline 15,311.0 µs, noise 1.3%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 26.12,
            "unit": "% of baseline",
            "extra": "head 43,061.9 µs, baseline 164,831.6 µs, noise 3.3%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 92.52,
            "unit": "% of baseline",
            "extra": "head 10.3 µs, baseline 11.1 µs, noise 0.4%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 89.39,
            "unit": "% of baseline",
            "extra": "head 137.5 µs, baseline 153.8 µs, noise 0.9%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 91.28,
            "unit": "% of baseline",
            "extra": "head 1,457.0 µs, baseline 1,596.3 µs, noise 2.4%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 82.78,
            "unit": "% of baseline",
            "extra": "head 392.1 µs, baseline 473.7 µs, noise 2.6%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 80.72,
            "unit": "% of baseline",
            "extra": "head 3,430.4 µs, baseline 4,249.5 µs, noise 9.7%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 85.44,
            "unit": "% of baseline",
            "extra": "head 29,670.7 µs, baseline 34,727.4 µs, noise 0.1%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 76.09,
            "unit": "% of baseline",
            "extra": "head 0.5 µs, baseline 0.7 µs, noise 0.2%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 71.75,
            "unit": "% of baseline",
            "extra": "head 3.0 µs, baseline 4.2 µs, noise 0.3%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 88.85,
            "unit": "% of baseline",
            "extra": "head 37.3 µs, baseline 42.0 µs, noise 0.5%, AMD EPYC 7763 64-Core Processor"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e2af65b89d94cbb46ab0c1d32ea2aede20192e64",
          "message": "Reject expressions nested too deep before normalizing them (#73)\n\nNormalization recurses once per level of nesting, so a text INSERT with\nabout 100,000 nested ANDs overflowed the stack and aborted the server.\nWire input was already depth-checked as it was decoded, but text was not.\nDisjunctiveNormalForm::try_from now scans the ops once, iteratively, and\nreturns ExprError::TooDeep past MAX_DEPTH, covering every path.\n\nMAX_DEPTH drops from 1,000 to 256: measured on a 2 MB stack, a debug\nbuild overflows at about 1,250 levels and a release one at 6,000-8,000,\nso 1,000 left almost no margin in debug. A too-deep wire expression now\nreplies InvalidExpression instead of BadRequest: it's the user's\nexpression, not a client bug.\n\nFixes #50\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS",
          "timestamp": "2026-11-21T18:06:52-05:00",
          "tree_id": "f9d637a455d239554043da8ae697579538be26d9",
          "url": "https://github.com/thomasmatecki/rump/commit/e2af65b89d94cbb46ab0c1d32ea2aede20192e64"
        },
        "date": 1795302936786,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 71.15,
            "unit": "% of baseline",
            "extra": "head 3,731.2 µs, baseline 5,244.1 µs, noise 1.3%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 57.89,
            "unit": "% of baseline",
            "extra": "head 3,750.6 µs, baseline 6,478.6 µs, noise 1.8%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 34.41,
            "unit": "% of baseline",
            "extra": "head 379.7 µs, baseline 1,103.5 µs, noise 1.7%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 28.84,
            "unit": "% of baseline",
            "extra": "head 3,209.4 µs, baseline 11,127.6 µs, noise 12.0%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 28.09,
            "unit": "% of baseline",
            "extra": "head 35,677.6 µs, baseline 127,004.8 µs, noise 3.1%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 94.91,
            "unit": "% of baseline",
            "extra": "head 7.2 µs, baseline 7.6 µs, noise 0.3%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 82.37,
            "unit": "% of baseline",
            "extra": "head 53.4 µs, baseline 64.8 µs, noise 10.3%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 91.76,
            "unit": "% of baseline",
            "extra": "head 1,225.7 µs, baseline 1,335.8 µs, noise 3.7%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 83.34,
            "unit": "% of baseline",
            "extra": "head 317.1 µs, baseline 380.5 µs, noise 11.5%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 91.66,
            "unit": "% of baseline",
            "extra": "head 3,203.3 µs, baseline 3,494.7 µs, noise 4.3%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 91.11,
            "unit": "% of baseline",
            "extra": "head 27,588.8 µs, baseline 30,282.1 µs, noise 2.3%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 79.99,
            "unit": "% of baseline",
            "extra": "head 0.4 µs, baseline 0.5 µs, noise 0.6%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 75.33,
            "unit": "% of baseline",
            "extra": "head 2.0 µs, baseline 2.6 µs, noise 3.1%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 77.65,
            "unit": "% of baseline",
            "extra": "head 20.6 µs, baseline 26.5 µs, noise 0.5%, AMD EPYC 9V45 96-Core Processor"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0ab7434f8a27507d4f174306565736a76bf458e5",
          "message": "Cap connections and close idle or stalled ones (#72)\n\n* Cap connections and close idle or stalled ones\n\nThe server accepted every connection and kept it open as long as the\nclient liked, so clients could exhaust memory or file descriptors, hold\na connection forever by going quiet, or trickle a frame indefinitely.\n\nserve now takes Limits, built from three new options: --max-connections\n(a semaphore permit taken before each accept, so at the cap new clients\nwait in the listen backlog), --idle-timeout (the wait for the start of\neach message, handshake included; 0 disables it) and --frame-deadline\n(the time a message may take once begun, to arrive or to be sent).\nClosing an idle or stalled connection is logged at debug.\n\nFixes #53\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* Log reaching the connection limit and closing idle or stalled connections\n\nReaching the limit is a `warn` and resuming an `info` with how long\naccepting paused; an idle close is an `info`, like any close, and a\nstalled one a `warn`, like any misbehaving client. Both were `debug`, so\nhidden at the default level.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS",
          "timestamp": "2026-11-21T18:37:52-05:00",
          "tree_id": "bd1e8b028d17a8a7529e39cf0fa954be5f6ebc8b",
          "url": "https://github.com/thomasmatecki/rump/commit/0ab7434f8a27507d4f174306565736a76bf458e5"
        },
        "date": 1795304803923,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 70.64,
            "unit": "% of baseline",
            "extra": "head 3,657.9 µs, baseline 5,178.2 µs, noise 0.3%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 57.37,
            "unit": "% of baseline",
            "extra": "head 3,729.9 µs, baseline 6,501.7 µs, noise 6.5%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 35.19,
            "unit": "% of baseline",
            "extra": "head 390.8 µs, baseline 1,110.6 µs, noise 2.9%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 29.52,
            "unit": "% of baseline",
            "extra": "head 3,379.0 µs, baseline 11,444.8 µs, noise 1.5%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 29.45,
            "unit": "% of baseline",
            "extra": "head 34,917.6 µs, baseline 118,573.7 µs, noise 2.1%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 88.84,
            "unit": "% of baseline",
            "extra": "head 6.8 µs, baseline 7.7 µs, noise 4.8%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 86.52,
            "unit": "% of baseline",
            "extra": "head 55.4 µs, baseline 64.0 µs, noise 1.1%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 91.51,
            "unit": "% of baseline",
            "extra": "head 1,257.1 µs, baseline 1,373.8 µs, noise 4.0%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 85.53,
            "unit": "% of baseline",
            "extra": "head 315.7 µs, baseline 369.1 µs, noise 7.5%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 87.53,
            "unit": "% of baseline",
            "extra": "head 3,126.6 µs, baseline 3,572.0 µs, noise 3.7%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 87.18,
            "unit": "% of baseline",
            "extra": "head 27,973.2 µs, baseline 32,086.6 µs, noise 1.4%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 79.59,
            "unit": "% of baseline",
            "extra": "head 0.4 µs, baseline 0.5 µs, noise 2.8%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 69.83,
            "unit": "% of baseline",
            "extra": "head 1.9 µs, baseline 2.8 µs, noise 4.1%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 71.56,
            "unit": "% of baseline",
            "extra": "head 20.6 µs, baseline 28.8 µs, noise 6.5%, AMD EPYC 9V45 96-Core Processor"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "70e1581fe9f35361b62a70cb8d97229cbeaf62b0",
          "message": "[performance] Bound connection buffers by the bytes they hold (#71)\n\nA connection kept its read buffer and reply builder at the largest message\nit had handled, and read_frame allocated a frame's announced length before\nany of it arrived, so an idle connection could hold up to 16 MiB.\n\nread_frame now reserves at most 64 KiB up front and grows the buffer as\nbytes arrive (take(len).read_to_end), and takes the limit as an argument.\nAfter each reply the server shrinks a read buffer over 64 KiB and replaces\na builder whose reply was over it. The new --max-frame flag lowers the\nlimit on frames the server reads; it defaults to 16 MiB, and joins the\nserver's other Limits as `max_frame`.\n\nFixes #52\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS",
          "timestamp": "2026-11-21T23:48:39Z",
          "tree_id": "7b717a8c017a7513f5ea9aba13d543e1183329cb",
          "url": "https://github.com/thomasmatecki/rump/commit/70e1581fe9f35361b62a70cb8d97229cbeaf62b0"
        },
        "date": 1795305514133,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 75.88,
            "unit": "% of baseline",
            "extra": "head 5,568.7 µs, baseline 7,338.9 µs, noise 15.3%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 61.34,
            "unit": "% of baseline",
            "extra": "head 4,110.9 µs, baseline 6,701.8 µs, noise 0.2%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 32.63,
            "unit": "% of baseline",
            "extra": "head 497.4 µs, baseline 1,524.5 µs, noise 0.6%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 28.41,
            "unit": "% of baseline",
            "extra": "head 4,214.6 µs, baseline 14,834.9 µs, noise 1.0%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 26.87,
            "unit": "% of baseline",
            "extra": "head 41,812.3 µs, baseline 155,635.4 µs, noise 1.9%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 84.96,
            "unit": "% of baseline",
            "extra": "head 9.6 µs, baseline 11.2 µs, noise 3.3%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 89.56,
            "unit": "% of baseline",
            "extra": "head 136.6 µs, baseline 152.6 µs, noise 0.6%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 92.06,
            "unit": "% of baseline",
            "extra": "head 1,447.6 µs, baseline 1,572.5 µs, noise 0.1%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 89.67,
            "unit": "% of baseline",
            "extra": "head 428.3 µs, baseline 477.6 µs, noise 4.7%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 88.08,
            "unit": "% of baseline",
            "extra": "head 3,442.1 µs, baseline 3,907.8 µs, noise 0.4%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 90.47,
            "unit": "% of baseline",
            "extra": "head 31,271.5 µs, baseline 34,567.5 µs, noise 0.2%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 76.86,
            "unit": "% of baseline",
            "extra": "head 0.5 µs, baseline 0.7 µs, noise 1.2%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 68.93,
            "unit": "% of baseline",
            "extra": "head 2.9 µs, baseline 4.2 µs, noise 0.5%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 70.18,
            "unit": "% of baseline",
            "extra": "head 29.4 µs, baseline 42.0 µs, noise 0.7%, AMD EPYC 7763 64-Core Processor"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3c4bd29c6adc2b10e1f0f8471d5e7132cd4bfb31",
          "message": "[performance] Execute commands in block_in_place off the I/O workers (#70)\n\n* [performance] Execute commands in block_in_place off the I/O workers\n\nA command waiting for a space's lock blocked its tokio worker, so as\nmany waiting commands as workers stalled every connection, including\nthose on other spaces and new handshakes. Running Session::execute in\nblock_in_place lets the runtime move the worker's other tasks to another\nthread while it waits. On a current-thread runtime, where block_in_place\npanics, commands still run directly.\n\nFixes #58\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* refactor",
          "timestamp": "2026-11-22T01:23:30Z",
          "tree_id": "52a046a5e5401f127835e3746b77be9cf2241b97",
          "url": "https://github.com/thomasmatecki/rump/commit/3c4bd29c6adc2b10e1f0f8471d5e7132cd4bfb31"
        },
        "date": 1795311090371,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 75,
            "unit": "% of baseline",
            "extra": "head 3,197.0 µs, baseline 4,262.7 µs, noise 0.5%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 61.48,
            "unit": "% of baseline",
            "extra": "head 3,129.9 µs, baseline 5,090.7 µs, noise 2.2%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 34.73,
            "unit": "% of baseline",
            "extra": "head 328.8 µs, baseline 946.8 µs, noise 4.1%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 29.85,
            "unit": "% of baseline",
            "extra": "head 2,700.0 µs, baseline 9,044.5 µs, noise 4.0%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 31.99,
            "unit": "% of baseline",
            "extra": "head 29,598.6 µs, baseline 92,526.5 µs, noise 4.3%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 88.76,
            "unit": "% of baseline",
            "extra": "head 5.8 µs, baseline 6.5 µs, noise 4.0%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 83.85,
            "unit": "% of baseline",
            "extra": "head 44.4 µs, baseline 52.9 µs, noise 2.9%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 91.33,
            "unit": "% of baseline",
            "extra": "head 1,044.0 µs, baseline 1,143.1 µs, noise 0.4%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 80.23,
            "unit": "% of baseline",
            "extra": "head 249.0 µs, baseline 310.4 µs, noise 1.8%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 84.88,
            "unit": "% of baseline",
            "extra": "head 2,554.7 µs, baseline 3,009.9 µs, noise 0.6%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 85.72,
            "unit": "% of baseline",
            "extra": "head 22,846.7 µs, baseline 26,652.6 µs, noise 0.1%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 84.9,
            "unit": "% of baseline",
            "extra": "head 0.3 µs, baseline 0.4 µs, noise 1.7%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 69.83,
            "unit": "% of baseline",
            "extra": "head 1.6 µs, baseline 2.3 µs, noise 0.4%, AMD EPYC 9V45 96-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 73.52,
            "unit": "% of baseline",
            "extra": "head 17.4 µs, baseline 23.6 µs, noise 0.3%, AMD EPYC 9V45 96-Core Processor"
          }
        ]
      },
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
          "id": "bfdb98316a62a9924d9468b9df7e2320949a6945",
          "message": "[readability] Restore \"The meat and potatoes\" on MatchList::next\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS",
          "timestamp": "2026-11-22T17:25:41Z",
          "tree_id": "bdfe7ad6f715ea42db17885eaab23ff17ea42fb2",
          "url": "https://github.com/thomasmatecki/rump/commit/bfdb98316a62a9924d9468b9df7e2320949a6945"
        },
        "date": 1795369005419,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 74.92,
            "unit": "% of baseline",
            "extra": "head 5,203.2 µs, baseline 6,945.2 µs, noise 0.9%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 55.37,
            "unit": "% of baseline",
            "extra": "head 4,139.6 µs, baseline 7,476.3 µs, noise 15.4%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 32.4,
            "unit": "% of baseline",
            "extra": "head 501.5 µs, baseline 1,547.6 µs, noise 2.1%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 32.19,
            "unit": "% of baseline",
            "extra": "head 4,985.1 µs, baseline 15,487.6 µs, noise 0.8%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 26.9,
            "unit": "% of baseline",
            "extra": "head 43,726.2 µs, baseline 162,564.1 µs, noise 5.4%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 83.44,
            "unit": "% of baseline",
            "extra": "head 9.3 µs, baseline 11.2 µs, noise 3.1%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 90.07,
            "unit": "% of baseline",
            "extra": "head 137.0 µs, baseline 152.1 µs, noise 0.3%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 92.18,
            "unit": "% of baseline",
            "extra": "head 1,451.3 µs, baseline 1,574.5 µs, noise 0.1%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 86.13,
            "unit": "% of baseline",
            "extra": "head 404.5 µs, baseline 469.6 µs, noise 1.8%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 86.46,
            "unit": "% of baseline",
            "extra": "head 3,429.7 µs, baseline 3,966.9 µs, noise 3.4%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 80.91,
            "unit": "% of baseline",
            "extra": "head 29,949.7 µs, baseline 37,014.7 µs, noise 12.0%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 81.15,
            "unit": "% of baseline",
            "extra": "head 0.6 µs, baseline 0.7 µs, noise 0.6%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 73.01,
            "unit": "% of baseline",
            "extra": "head 3.0 µs, baseline 4.2 µs, noise 0.0%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 72.28,
            "unit": "% of baseline",
            "extra": "head 30.3 µs, baseline 42.0 µs, noise 0.3%, AMD EPYC 7763 64-Core Processor"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3e9fba6f8a51f53a9553b0c610723397b34f7b40",
          "message": "Otel pyroscope (#81)\n\n* [ergonomics] Link traces to CPU profiles with Tempo, Pyroscope and Grafana\n\nA `profiling` feature exports the server's spans over OTLP and its CPU\nprofiles to Pyroscope, labelling each sample with the id of the span it\nran in, so Grafana shows a span's profile. The devcontainer moves to\nDocker Compose, with Tempo, Pyroscope and Grafana beside it.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* [readability] Wiki: how to profile a load against the server\n\nBumps rump.wiki to add PROFILING: build with the profiling feature, drive\nthe server with a generated load, and read the flame graph and span\nprofiles in Grafana.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* Tag profiles with OTEL_RESOURCE_ATTRIBUTES\n\nSpans already carry OTEL_RESOURCE_ATTRIBUTES on their resource; Pyroscope's\nagent ignored it. Pass the same attributes to it as tags, so one variable\n(e.g. commit=…,run=…) tells benchmark runs apart in both.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* [readability] Wiki: tagging profiled runs, and why long runs lose traces\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* Set up profiling",
          "timestamp": "2026-11-23T08:43:43-05:00",
          "tree_id": "4d532971fa4396394812ea3dda7094b47733a5cb",
          "url": "https://github.com/thomasmatecki/rump/commit/3e9fba6f8a51f53a9553b0c610723397b34f7b40"
        },
        "date": 1795442024371,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine/insert/1000",
            "value": 76.42,
            "unit": "% of baseline",
            "extra": "head 5,507.2 µs, baseline 7,206.5 µs, noise 0.3%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "engine/match/10000",
            "value": 63.24,
            "unit": "% of baseline",
            "extra": "head 4,547.0 µs, baseline 7,190.1 µs, noise 3.3%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/1000",
            "value": 33.11,
            "unit": "% of baseline",
            "extra": "head 538.1 µs, baseline 1,625.2 µs, noise 2.1%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 29.01,
            "unit": "% of baseline",
            "extra": "head 4,473.9 µs, baseline 15,424.3 µs, noise 0.0%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 28.17,
            "unit": "% of baseline",
            "extra": "head 44,974.8 µs, baseline 159,638.0 µs, noise 0.3%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 83.02,
            "unit": "% of baseline",
            "extra": "head 10.1 µs, baseline 12.1 µs, noise 8.0%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 88.84,
            "unit": "% of baseline",
            "extra": "head 82.9 µs, baseline 93.3 µs, noise 0.8%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 96.01,
            "unit": "% of baseline",
            "extra": "head 1,636.3 µs, baseline 1,704.3 µs, noise 0.2%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 68.07,
            "unit": "% of baseline",
            "extra": "head 323.0 µs, baseline 474.4 µs, noise 5.8%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 87.08,
            "unit": "% of baseline",
            "extra": "head 3,772.3 µs, baseline 4,332.0 µs, noise 0.3%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 85.62,
            "unit": "% of baseline",
            "extra": "head 32,847.7 µs, baseline 38,366.8 µs, noise 2.1%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 78.59,
            "unit": "% of baseline",
            "extra": "head 0.5 µs, baseline 0.7 µs, noise 0.5%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 71.42,
            "unit": "% of baseline",
            "extra": "head 3.1 µs, baseline 4.3 µs, noise 0.1%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 73.94,
            "unit": "% of baseline",
            "extra": "head 32.1 µs, baseline 43.4 µs, noise 2.5%, AMD EPYC 9V74 80-Core Processor"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2a88fc4b35331bb28b28a934c99cacd22b33f439",
          "message": "Split engine benchmarks into client and server costs (#85)\n\n* Split engine benchmarks into client and server costs\n\nThe engine benchmarks parsed command text and ran it in a space, so a\nchange in the client's parser showed up as a server regression (#84's\n+15% on engine/insert was all in the expression parser). The client\nparses and encodes; the server decodes, runs and encodes the reply.\n`client/{insert,match}` and `server/{insert,match}` now measure each half\nalone, in both the wall-clock and instruction benches.\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs\n\n* [ergonomics] Bump the wiki for the BENCHMARKS page\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs",
          "timestamp": "2026-11-23T19:54:44-05:00",
          "tree_id": "3d5811741728d26e982c68c0163b1d9ab2507e1d",
          "url": "https://github.com/thomasmatecki/rump/commit/2a88fc4b35331bb28b28a934c99cacd22b33f439"
        },
        "date": 1795482304132,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 32.39,
            "unit": "% of baseline",
            "extra": "head 496.1 µs, baseline 1,531.5 µs, noise 0.3%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 25.25,
            "unit": "% of baseline",
            "extra": "head 4,190.2 µs, baseline 16,592.4 µs, noise 14.8%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 26.73,
            "unit": "% of baseline",
            "extra": "head 42,736.0 µs, baseline 159,863.0 µs, noise 0.2%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 83.64,
            "unit": "% of baseline",
            "extra": "head 9.3 µs, baseline 11.1 µs, noise 1.0%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 89.49,
            "unit": "% of baseline",
            "extra": "head 136.7 µs, baseline 152.8 µs, noise 0.4%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 85.06,
            "unit": "% of baseline",
            "extra": "head 1,440.8 µs, baseline 1,693.9 µs, noise 13.5%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 85.27,
            "unit": "% of baseline",
            "extra": "head 396.0 µs, baseline 464.4 µs, noise 0.1%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 88.56,
            "unit": "% of baseline",
            "extra": "head 3,465.0 µs, baseline 3,912.5 µs, noise 0.3%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 85.79,
            "unit": "% of baseline",
            "extra": "head 29,781.4 µs, baseline 34,713.6 µs, noise 0.4%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 78.6,
            "unit": "% of baseline",
            "extra": "head 0.5 µs, baseline 0.7 µs, noise 0.7%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 89.47,
            "unit": "% of baseline",
            "extra": "head 3.7 µs, baseline 4.2 µs, noise 2.1%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 71.79,
            "unit": "% of baseline",
            "extra": "head 31.1 µs, baseline 43.4 µs, noise 5.9%, AMD EPYC 7763 64-Core Processor"
          }
        ]
      },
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
          "id": "00ea75e41bffc54e1b70f1a053397cc56805d8fd",
          "message": "Merge remote-tracking branch 'origin/main'",
          "timestamp": "2026-11-24T00:56:10Z",
          "tree_id": "1096c2894ad039bda61b1ac6f1ce1a00fe609dde",
          "url": "https://github.com/thomasmatecki/rump/commit/00ea75e41bffc54e1b70f1a053397cc56805d8fd"
        },
        "date": 1795482395667,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 30.9,
            "unit": "% of baseline",
            "extra": "head 496.3 µs, baseline 1,606.2 µs, noise 8.2%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 27.86,
            "unit": "% of baseline",
            "extra": "head 4,170.8 µs, baseline 14,970.8 µs, noise 2.8%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 26.35,
            "unit": "% of baseline",
            "extra": "head 41,039.2 µs, baseline 155,750.5 µs, noise 2.7%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 82.38,
            "unit": "% of baseline",
            "extra": "head 9.3 µs, baseline 11.3 µs, noise 0.4%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 89.4,
            "unit": "% of baseline",
            "extra": "head 137.3 µs, baseline 153.6 µs, noise 0.6%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 90.49,
            "unit": "% of baseline",
            "extra": "head 1,442.5 µs, baseline 1,594.1 µs, noise 1.6%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 84.12,
            "unit": "% of baseline",
            "extra": "head 392.4 µs, baseline 466.5 µs, noise 0.1%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 89,
            "unit": "% of baseline",
            "extra": "head 3,474.2 µs, baseline 3,903.6 µs, noise 0.6%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 85.64,
            "unit": "% of baseline",
            "extra": "head 29,621.9 µs, baseline 34,588.6 µs, noise 0.9%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 87.64,
            "unit": "% of baseline",
            "extra": "head 0.6 µs, baseline 0.7 µs, noise 2.1%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 68.25,
            "unit": "% of baseline",
            "extra": "head 3.1 µs, baseline 4.5 µs, noise 15.9%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 74.55,
            "unit": "% of baseline",
            "extra": "head 31.2 µs, baseline 41.8 µs, noise 0.1%, AMD EPYC 7763 64-Core Processor"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ab9ab89b1ecbd0e40da2eecbf5eef3c7f83da32f",
          "message": "Run every workflow on the self-hosted runner scale set (#75)\n\n* Run every workflow on the self-hosted runner scale set\n\nEvery job now asks for `self-hosted`. The Rust job installs its toolchain\nwith dtolnay/rust-toolchain, like the others, instead of relying on the\none preinstalled on GitHub's images.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* ci: trigger self-hosted runner check\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Sonnet 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-11-23T20:40:21-05:00",
          "tree_id": "6879cebca1ac8abc59250508f057d89d8b7f4c6a",
          "url": "https://github.com/thomasmatecki/rump/commit/ab9ab89b1ecbd0e40da2eecbf5eef3c7f83da32f"
        },
        "date": 1795485387547,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 16.72,
            "unit": "% of baseline",
            "extra": "head 629.1 µs, baseline 3,761.9 µs, noise 10.5%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/10000",
            "value": 16.21,
            "unit": "% of baseline",
            "extra": "head 6,920.5 µs, baseline 42,696.4 µs, noise 2.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/100000",
            "value": 17.19,
            "unit": "% of baseline",
            "extra": "head 61,125.0 µs, baseline 355,486.1 µs, noise 49.1%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 102.25,
            "unit": "% of baseline",
            "extra": "head 22.3 µs, baseline 21.8 µs, noise 11.9%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 57.23,
            "unit": "% of baseline",
            "extra": "head 218.0 µs, baseline 380.9 µs, noise 44.2%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 59.93,
            "unit": "% of baseline",
            "extra": "head 2,010.4 µs, baseline 3,354.5 µs, noise 5.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 90.04,
            "unit": "% of baseline",
            "extra": "head 808.0 µs, baseline 897.4 µs, noise 11.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 73.16,
            "unit": "% of baseline",
            "extra": "head 4,883.7 µs, baseline 6,675.7 µs, noise 24.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 59.73,
            "unit": "% of baseline",
            "extra": "head 39,287.2 µs, baseline 65,772.9 µs, noise 31.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 100.34,
            "unit": "% of baseline",
            "extra": "head 1.4 µs, baseline 1.4 µs, noise 29.7%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 42.51,
            "unit": "% of baseline",
            "extra": "head 4.9 µs, baseline 11.5 µs, noise 20.9%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 41.41,
            "unit": "% of baseline",
            "extra": "head 43.7 µs, baseline 105.5 µs, noise 21.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          }
        ]
      },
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
          "id": "e695f4846bb02e36b100f266a4f8a5a52b792c68",
          "message": "[ergonomics] Cache cargo downloads and compiled dependencies in CI\n\nSelf-hosted runners start empty, so every job downloaded the registry\nand rebuilt every dependency. Swatinem/rust-cache restores them from the\nlast run on main; PRs read that cache without writing their own. The\nbench workflows drop their criterion and gungraun results before the\ncache saves, so no run reads another's baselines as its own.\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs",
          "timestamp": "2026-11-24T01:52:30Z",
          "tree_id": "276814ab38eeb545bcca445a9321c07e7a5618b7",
          "url": "https://github.com/thomasmatecki/rump/commit/e695f4846bb02e36b100f266a4f8a5a52b792c68"
        },
        "date": 1795485980608,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 33.69,
            "unit": "% of baseline",
            "extra": "head 632.9 µs, baseline 1,878.6 µs, noise 1.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/10000",
            "value": 25.72,
            "unit": "% of baseline",
            "extra": "head 6,161.4 µs, baseline 23,953.5 µs, noise 39.0%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/100000",
            "value": 28.14,
            "unit": "% of baseline",
            "extra": "head 56,330.1 µs, baseline 200,156.2 µs, noise 12.1%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 124.91,
            "unit": "% of baseline",
            "extra": "head 21.1 µs, baseline 16.9 µs, noise 11.0%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 103.83,
            "unit": "% of baseline",
            "extra": "head 210.1 µs, baseline 202.4 µs, noise 6.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 108.16,
            "unit": "% of baseline",
            "extra": "head 2,048.8 µs, baseline 1,894.2 µs, noise 0.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 99.1,
            "unit": "% of baseline",
            "extra": "head 707.3 µs, baseline 713.7 µs, noise 15.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 95.01,
            "unit": "% of baseline",
            "extra": "head 4,580.9 µs, baseline 4,821.4 µs, noise 8.0%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 100.79,
            "unit": "% of baseline",
            "extra": "head 40,763.3 µs, baseline 40,444.0 µs, noise 1.7%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 118.46,
            "unit": "% of baseline",
            "extra": "head 1.1 µs, baseline 0.9 µs, noise 8.0%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 102.47,
            "unit": "% of baseline",
            "extra": "head 5.6 µs, baseline 5.5 µs, noise 0.0%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 96.85,
            "unit": "% of baseline",
            "extra": "head 53.8 µs, baseline 55.6 µs, noise 1.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e694e6ef76792242745d5e080e04f2462f5b13b4",
          "message": "Settle heap (#89)\n\n* Run each query benchmark once in setup, so the heap is settled\n\nSetup builds an index and frees what it no longer needs, and glibc sorts\nthose free chunks on the first allocation that misses its thread cache.\nThat was landing in the measured query: #84's hot n10000 went up 31% on\nx86_64, all in _int_malloc, with rump's code unchanged. Running the work\nonce in setup leaves the heap as the work itself leaves it.\n\nFixes #88\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs\n\n* [ergonomics] Bump the wiki for #88\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs",
          "timestamp": "2026-11-24T02:42:04Z",
          "tree_id": "7f4cf73c39e0841c8a805d1be590b02eefb31925",
          "url": "https://github.com/thomasmatecki/rump/commit/e694e6ef76792242745d5e080e04f2462f5b13b4"
        },
        "date": 1795488681700,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 28.6,
            "unit": "% of baseline",
            "extra": "head 577.6 µs, baseline 2,019.7 µs, noise 7.1%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/10000",
            "value": 28.8,
            "unit": "% of baseline",
            "extra": "head 5,571.0 µs, baseline 19,346.1 µs, noise 5.0%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/100000",
            "value": 25.45,
            "unit": "% of baseline",
            "extra": "head 50,662.1 µs, baseline 199,061.9 µs, noise 8.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 60.38,
            "unit": "% of baseline",
            "extra": "head 11.4 µs, baseline 18.9 µs, noise 33.2%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 69.34,
            "unit": "% of baseline",
            "extra": "head 176.1 µs, baseline 253.9 µs, noise 36.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 116.86,
            "unit": "% of baseline",
            "extra": "head 2,259.6 µs, baseline 1,933.5 µs, noise 2.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 72.24,
            "unit": "% of baseline",
            "extra": "head 561.5 µs, baseline 777.3 µs, noise 19.5%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 65.01,
            "unit": "% of baseline",
            "extra": "head 4,120.2 µs, baseline 6,338.1 µs, noise 41.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 88.52,
            "unit": "% of baseline",
            "extra": "head 39,871.5 µs, baseline 45,044.5 µs, noise 1.2%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 53.88,
            "unit": "% of baseline",
            "extra": "head 0.7 µs, baseline 1.4 µs, noise 55.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 61.46,
            "unit": "% of baseline",
            "extra": "head 3.9 µs, baseline 6.4 µs, noise 21.7%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 84.99,
            "unit": "% of baseline",
            "extra": "head 49.8 µs, baseline 58.6 µs, noise 4.2%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ee3ceaee5b702959eae63c30952d4e0c028322ff",
          "message": "Fail the Instructions job on its 5% limit, and upload its profiles (#87)\n\n* Fail the Instructions job when a benchmark passes its limit\n\nThe head step piped cargo bench into tee under bash -e without pipefail,\nso the step took tee's status and gungraun's limit failure was dropped.\n\nFixes #86\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs\n\n* [ergonomics] Upload the Instructions job's callgrind profiles\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs\n\n* [ergonomics] Bump the wiki for #86\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs",
          "timestamp": "2026-11-24T02:57:42Z",
          "tree_id": "b143dda2985e49f94a0f645ff9fba4ddfa563aaa",
          "url": "https://github.com/thomasmatecki/rump/commit/ee3ceaee5b702959eae63c30952d4e0c028322ff"
        },
        "date": 1795489696335,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 31.68,
            "unit": "% of baseline",
            "extra": "head 755.6 µs, baseline 2,384.9 µs, noise 33.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/10000",
            "value": 26.43,
            "unit": "% of baseline",
            "extra": "head 5,426.6 µs, baseline 20,530.2 µs, noise 18.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/100000",
            "value": 29.2,
            "unit": "% of baseline",
            "extra": "head 59,112.7 µs, baseline 202,409.1 µs, noise 9.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 53.36,
            "unit": "% of baseline",
            "extra": "head 10.9 µs, baseline 20.4 µs, noise 35.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 73.18,
            "unit": "% of baseline",
            "extra": "head 205.9 µs, baseline 281.4 µs, noise 37.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 76.37,
            "unit": "% of baseline",
            "extra": "head 1,705.8 µs, baseline 2,233.5 µs, noise 28.7%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 65.81,
            "unit": "% of baseline",
            "extra": "head 575.7 µs, baseline 874.8 µs, noise 40.9%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 64.57,
            "unit": "% of baseline",
            "extra": "head 4,179.3 µs, baseline 6,472.8 µs, noise 36.7%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 71.68,
            "unit": "% of baseline",
            "extra": "head 34,775.1 µs, baseline 48,511.1 µs, noise 17.5%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 57.94,
            "unit": "% of baseline",
            "extra": "head 0.7 µs, baseline 1.2 µs, noise 36.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 59.69,
            "unit": "% of baseline",
            "extra": "head 3.9 µs, baseline 6.6 µs, noise 23.9%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 64.7,
            "unit": "% of baseline",
            "extra": "head 39.1 µs, baseline 60.4 µs, noise 15.0%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f18742e82c092d13186045a1eaa07ea52050c4ce",
          "message": "Boolean values (#84)\n\n* Add boolean values: TRUE, FALSE, and a field alone as field = TRUE\n\nValue, ValueRef and Type gain a Boolean variant, so a field can be\ncompared with TRUE or FALSE in expressions, documents and assignments,\nand a schema types it as boolean. TRUE and FALSE are reserved words in\nboth grammars. A field alone is shorthand for `field = TRUE`, so\n`done AND NOT late` is `done = TRUE AND NOT late = TRUE`; `NOT late` then\nholds when late is FALSE or missing. Booleans can't be ordered.\n\nThe wire format adds Term.bools, Field.bool and AttributeType.Boolean at\nthe end, as wire.fbs requires, and PROTOCOL_VERSION becomes 2: an older\nserver would read a term of booleans as an empty set, so a client refuses\nto send booleans on a connection below BOOLEAN_VERSION.\n\nClaude-Session: 90bb29af-94c9-4bef-88e3-c4ac8ca15e38\n\n* Benchmark match_iter on boolean fields\n\nA booleans workload draws #82's atoms workload as values: the same seeds,\n1–4 literals over 1,000 skewed fields, `f = TRUE` or `NOT f`, and sets of\nabout 20 fields at TRUE. It runs in both the wall-clock and instruction\nbenches, so the DocumentStore index can be compared with #82's AtomStore\non the same propositions.\n\nClaude-Session: 90bb29af-94c9-4bef-88e3-c4ac8ca15e38\n\n* [performance] Hash ValueRef by hand, so it's inlined\n\nWith a third variant, the derived Hash was no longer inlined into the\nindex's posting-key lookups: build_index ran 15–16% more instructions,\n29.8M of them in calls to ValueRef::hash. A hand-written impl, a tag byte\nthen the value, marked inline(always), brings build_index back to within\n2% of main and match_iter to parity in time.\n\nClaude-Session: 90bb29af-94c9-4bef-88e3-c4ac8ca15e38\n\n* Drop protocol-version handling for booleans\n\nrump is pre-release, so the protocol version stays at 1 for now: the\nschema still gains its boolean fields at the end, but PROTOCOL_VERSION,\nBOOLEAN_VERSION and the client's refusal to send booleans to an older\nserver go. Versions start counting once there are released peers to\nstay compatible with.\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs\n\n* [performance] Key the index by a 16-byte value, with booleans as 0 and 1\n\nA third ValueRef variant needs a tag of its own, so ValueRef grew from 16\nto 24 bytes and is passed through memory rather than in two registers.\nWith it in the index's hot path, building an index of 100,000\nconjunctions took 29.5 ms against main's 20.7, though instructions rose\nonly 2%: making main's ValueRef 24 bytes, with no booleans, reproduced it.\n\nThe index now converts each value once, where it enters, into its own\nIndexValueRef: a string or an integer, 16 bytes, with a boolean as 0 or 1.\nPosting keys store the owned IndexValue. A boolean never meets an integer\nit equals, since posting keys are per field and a space rejects a value of\nanother type than its field's; tests cover both. Building is back to\n20.1 ms.\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs\n\n* Restore the boolean workload imports lost in the merge with main\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs\n\n* [performance] Decode a term's values without a three-way chain\n\nCollecting ints.chain(strings).chain(bools) stopped inlining the chain's\nnext, so each decoded value paid for a call: about 95 instructions per\nterm on server_insert. Sizing the Vec once and extending it per type\ntakes server_insert n1000 from +3.3% over main to +1.5%. The rest is the\nverifier checking Term.bools and Field.bool, and the third Value variant.\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs\n\n* small optimizations",
          "timestamp": "2026-11-23T23:02:35-05:00",
          "tree_id": "bbb9e33877d3c0d643a38e2733c1065da2f27f80",
          "url": "https://github.com/thomasmatecki/rump/commit/f18742e82c092d13186045a1eaa07ea52050c4ce"
        },
        "date": 1795493510737,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 30.98,
            "unit": "% of baseline",
            "extra": "head 656.1 µs, baseline 2,118.0 µs, noise 8.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/10000",
            "value": 30.84,
            "unit": "% of baseline",
            "extra": "head 6,314.5 µs, baseline 20,477.9 µs, noise 12.1%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/100000",
            "value": 24.63,
            "unit": "% of baseline",
            "extra": "head 53,547.7 µs, baseline 217,381.5 µs, noise 17.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 61.94,
            "unit": "% of baseline",
            "extra": "head 11.7 µs, baseline 18.8 µs, noise 20.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 86.81,
            "unit": "% of baseline",
            "extra": "head 200.6 µs, baseline 231.1 µs, noise 18.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 86.67,
            "unit": "% of baseline",
            "extra": "head 1,746.7 µs, baseline 2,015.4 µs, noise 2.1%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 68.67,
            "unit": "% of baseline",
            "extra": "head 560.3 µs, baseline 816.0 µs, noise 31.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 72.65,
            "unit": "% of baseline",
            "extra": "head 4,473.0 µs, baseline 6,157.2 µs, noise 30.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 74.81,
            "unit": "% of baseline",
            "extra": "head 36,462.8 µs, baseline 48,738.1 µs, noise 21.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 71.71,
            "unit": "% of baseline",
            "extra": "head 0.8 µs, baseline 1.1 µs, noise 18.7%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 64.13,
            "unit": "% of baseline",
            "extra": "head 4.1 µs, baseline 6.4 µs, noise 16.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 65.24,
            "unit": "% of baseline",
            "extra": "head 40.4 µs, baseline 61.9 µs, noise 6.1%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          }
        ]
      },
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
          "id": "a31970933841a79280a40bfb70a3ab85194c6e2d",
          "message": "Switch to hosted runners",
          "timestamp": "2026-11-24T10:39:48Z",
          "tree_id": "b1eb5f0536dd3c09701620ba0a6cb41e123351ba",
          "url": "https://github.com/thomasmatecki/rump/commit/a31970933841a79280a40bfb70a3ab85194c6e2d"
        },
        "date": 1795517397097,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 35.32,
            "unit": "% of baseline",
            "extra": "head 515.7 µs, baseline 1,460.2 µs, noise 0.4%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "insert/10000",
            "value": 28.97,
            "unit": "% of baseline",
            "extra": "head 3,999.5 µs, baseline 13,806.0 µs, noise 0.6%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "insert/100000",
            "value": 30.49,
            "unit": "% of baseline",
            "extra": "head 43,504.5 µs, baseline 142,669.1 µs, noise 0.5%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 84.95,
            "unit": "% of baseline",
            "extra": "head 9.0 µs, baseline 10.6 µs, noise 0.2%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 89.42,
            "unit": "% of baseline",
            "extra": "head 145.6 µs, baseline 162.9 µs, noise 0.0%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 88.43,
            "unit": "% of baseline",
            "extra": "head 1,655.5 µs, baseline 1,872.2 µs, noise 6.5%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 89.61,
            "unit": "% of baseline",
            "extra": "head 473.7 µs, baseline 528.7 µs, noise 1.0%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 90.64,
            "unit": "% of baseline",
            "extra": "head 4,043.7 µs, baseline 4,461.5 µs, noise 0.7%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 85.64,
            "unit": "% of baseline",
            "extra": "head 34,730.7 µs, baseline 40,556.3 µs, noise 6.2%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 79.01,
            "unit": "% of baseline",
            "extra": "head 0.5 µs, baseline 0.6 µs, noise 1.0%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 71.96,
            "unit": "% of baseline",
            "extra": "head 2.6 µs, baseline 3.6 µs, noise 2.0%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 75.56,
            "unit": "% of baseline",
            "extra": "head 26.4 µs, baseline 34.9 µs, noise 0.8%, INTEL(R) XEON(R) PLATINUM 8573C"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "613882a88a9f6f5df7d9f43169c24efb22e938b4",
          "message": "Owned DESCRIBE response; ids and epoch in replies for a client cache (#76)\n\n* Return execute's response instead of passing it to a callback\n\nDESCRIBE now replies with Described, an owned copy of the schema taken\nunder its read lock, so no response borrows the lock or the Arc<Space>\na session's `DESCRIBE <name>` looks up. Space::execute and\nSession::execute return a Result; the console prints it and the\nnetwork encodes it. MATCH still borrows its documents, which live as\nlong as the space.\n\nFixes #74\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* Send attribute ids, the space's epoch and an INSERT's new attributes\n\nSo a client can cache a space's field ids (#51): DESCRIBE's attributes\ncarry their ids and the space's epoch, Welcome carries the epoch of the\nsession's space, and Inserted lists the attributes the INSERT added,\nwith their ids. The epoch is random per Space, so one recreated under\nthe same name, e.g. after a restart, tells a client its ids are stale.\nAll of it is new fields at the ends of tables: older peers ignore them.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* cleanup",
          "timestamp": "2026-11-24T10:44:02Z",
          "tree_id": "778b5515ccbb5b05b343c5e1c8278b87a95f4abe",
          "url": "https://github.com/thomasmatecki/rump/commit/613882a88a9f6f5df7d9f43169c24efb22e938b4"
        },
        "date": 1795517605783,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 35.97,
            "unit": "% of baseline",
            "extra": "head 441.1 µs, baseline 1,226.1 µs, noise 1.9%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 29.74,
            "unit": "% of baseline",
            "extra": "head 3,531.7 µs, baseline 11,877.0 µs, noise 0.3%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 27.97,
            "unit": "% of baseline",
            "extra": "head 35,161.3 µs, baseline 125,718.6 µs, noise 2.3%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 84.4,
            "unit": "% of baseline",
            "extra": "head 7.7 µs, baseline 9.2 µs, noise 2.7%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 98.3,
            "unit": "% of baseline",
            "extra": "head 81.3 µs, baseline 82.7 µs, noise 22.4%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 97.11,
            "unit": "% of baseline",
            "extra": "head 1,280.3 µs, baseline 1,318.4 µs, noise 0.0%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 83.94,
            "unit": "% of baseline",
            "extra": "head 284.8 µs, baseline 339.3 µs, noise 0.9%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 89.31,
            "unit": "% of baseline",
            "extra": "head 2,980.4 µs, baseline 3,337.3 µs, noise 0.2%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 87.06,
            "unit": "% of baseline",
            "extra": "head 25,643.1 µs, baseline 29,454.0 µs, noise 0.5%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 75.62,
            "unit": "% of baseline",
            "extra": "head 0.4 µs, baseline 0.5 µs, noise 1.0%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 68.59,
            "unit": "% of baseline",
            "extra": "head 2.3 µs, baseline 3.3 µs, noise 0.2%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 70.38,
            "unit": "% of baseline",
            "extra": "head 23.6 µs, baseline 33.5 µs, noise 2.8%, AMD EPYC 9V74 80-Core Processor"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1c0e810a8643613779f0cdf31f8df847de4d6875",
          "message": "Store the schema by id, and let DESCRIBE ask from an id on (#77)\n\n* Return execute's response instead of passing it to a callback\n\nDESCRIBE now replies with Described, an owned copy of the schema taken\nunder its read lock, so no response borrows the lock or the Arc<Space>\na session's `DESCRIBE <name>` looks up. Space::execute and\nSession::execute return a Result; the console prints it and the\nnetwork encodes it. MATCH still borrows its documents, which live as\nlong as the space.\n\nFixes #74\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* Send attribute ids, the space's epoch and an INSERT's new attributes\n\nSo a client can cache a space's field ids (#51): DESCRIBE's attributes\ncarry their ids and the space's epoch, Welcome carries the epoch of the\nsession's space, and Inserted lists the attributes the INSERT added,\nwith their ids. The epoch is random per Space, so one recreated under\nthe same name, e.g. after a restart, tells a client its ids are stale.\nAll of it is new fields at the ends of tables: older peers ignore them.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* Store the schema by id, and let DESCRIBE ask from an id on\n\nThe schema keeps each attribute's name and type at its id's index too,\nso `Schema::since(from)` is a slice: the attributes a client that knows\nthe ids before `from` is missing. `Describe.from` (0 from text and older\nclients) asks for them, and `Described` lists them in id order. The\nconsole and the client still print DESCRIBE by name.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* remove default BooleanExpr K, scheam cleanup",
          "timestamp": "2026-11-24T11:23:44Z",
          "tree_id": "1d72f69cab6083abadc250c6ea78e1e2769b0369",
          "url": "https://github.com/thomasmatecki/rump/commit/1c0e810a8643613779f0cdf31f8df847de4d6875"
        },
        "date": 1795519889612,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 33.23,
            "unit": "% of baseline",
            "extra": "head 472.8 µs, baseline 1,422.8 µs, noise 1.7%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "insert/10000",
            "value": 29.38,
            "unit": "% of baseline",
            "extra": "head 3,922.9 µs, baseline 13,352.6 µs, noise 0.2%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "insert/100000",
            "value": 29.87,
            "unit": "% of baseline",
            "extra": "head 41,722.7 µs, baseline 139,687.0 µs, noise 0.4%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 83.27,
            "unit": "% of baseline",
            "extra": "head 8.5 µs, baseline 10.2 µs, noise 4.5%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 86.44,
            "unit": "% of baseline",
            "extra": "head 137.2 µs, baseline 158.8 µs, noise 1.3%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 90.06,
            "unit": "% of baseline",
            "extra": "head 1,554.4 µs, baseline 1,725.9 µs, noise 1.7%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 93.32,
            "unit": "% of baseline",
            "extra": "head 469.2 µs, baseline 502.8 µs, noise 3.6%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 93.02,
            "unit": "% of baseline",
            "extra": "head 4,014.3 µs, baseline 4,315.6 µs, noise 0.8%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 92.1,
            "unit": "% of baseline",
            "extra": "head 34,578.0 µs, baseline 37,543.6 µs, noise 1.8%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 86.42,
            "unit": "% of baseline",
            "extra": "head 0.5 µs, baseline 0.6 µs, noise 1.0%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 80.64,
            "unit": "% of baseline",
            "extra": "head 2.7 µs, baseline 3.4 µs, noise 0.2%, INTEL(R) XEON(R) PLATINUM 8573C"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 86.94,
            "unit": "% of baseline",
            "extra": "head 29.0 µs, baseline 33.4 µs, noise 0.2%, INTEL(R) XEON(R) PLATINUM 8573C"
          }
        ]
      },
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
          "id": "ac9a66d1f973488a6df34e3d5708ac7a79ff2ffe",
          "message": "self-hosted",
          "timestamp": "2026-11-25T01:21:29Z",
          "tree_id": "01cfd184e4ac4acac20700fd0d6229bea6cd6d11",
          "url": "https://github.com/thomasmatecki/rump/commit/ac9a66d1f973488a6df34e3d5708ac7a79ff2ffe"
        },
        "date": 1795571463634,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 31.06,
            "unit": "% of baseline",
            "extra": "head 617.3 µs, baseline 1,987.1 µs, noise 6.7%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/10000",
            "value": 23.08,
            "unit": "% of baseline",
            "extra": "head 5,257.3 µs, baseline 22,775.6 µs, noise 20.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/100000",
            "value": 25.35,
            "unit": "% of baseline",
            "extra": "head 56,064.5 µs, baseline 221,166.4 µs, noise 18.2%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 63.23,
            "unit": "% of baseline",
            "extra": "head 12.3 µs, baseline 19.4 µs, noise 34.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 61.1,
            "unit": "% of baseline",
            "extra": "head 181.1 µs, baseline 296.4 µs, noise 45.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 81.57,
            "unit": "% of baseline",
            "extra": "head 1,711.1 µs, baseline 2,097.8 µs, noise 6.1%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 103.82,
            "unit": "% of baseline",
            "extra": "head 701.7 µs, baseline 675.9 µs, noise 6.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 58.38,
            "unit": "% of baseline",
            "extra": "head 4,140.2 µs, baseline 7,091.9 µs, noise 44.1%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 72.61,
            "unit": "% of baseline",
            "extra": "head 35,889.0 µs, baseline 49,426.5 µs, noise 18.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 46.42,
            "unit": "% of baseline",
            "extra": "head 0.7 µs, baseline 1.6 µs, noise 60.0%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 44.18,
            "unit": "% of baseline",
            "extra": "head 3.8 µs, baseline 8.6 µs, noise 52.7%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 67.01,
            "unit": "% of baseline",
            "extra": "head 47.7 µs, baseline 71.2 µs, noise 26.9%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c6a12cee4c06ac60292de9bbf3b413cb40d914f2",
          "message": "Build benchmarks with one codegen unit (#92)\n\n* [ergonomics] Build benchmarks with one codegen unit\n\nWith the default 16, which functions share a unit decides what LLVM\ninlines, and unrelated code moved it: #80 changes no index code but moved\nbuild_index by +6.6% on x86_64 (-7% on aarch64), all from RawTable::find\nmoving in and out of post_at. With one unit, main and #80 agree within\n0.1%. The workflows set it by env too, so a base that predates\n[profile.bench] builds the same way.\n\nFixes #91\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs\n\n* [ergonomics] Bump the wiki for #91\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs",
          "timestamp": "2026-11-24T21:28:15-05:00",
          "tree_id": "9ce1afffdab6c7fcad16af17790585b994342658",
          "url": "https://github.com/thomasmatecki/rump/commit/c6a12cee4c06ac60292de9bbf3b413cb40d914f2"
        },
        "date": 1795574550374,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 30.76,
            "unit": "% of baseline",
            "extra": "head 594.9 µs, baseline 1,933.8 µs, noise 13.9%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/10000",
            "value": 27.66,
            "unit": "% of baseline",
            "extra": "head 4,951.2 µs, baseline 17,902.3 µs, noise 8.0%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/100000",
            "value": 27.69,
            "unit": "% of baseline",
            "extra": "head 49,417.5 µs, baseline 178,499.1 µs, noise 10.1%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 71.22,
            "unit": "% of baseline",
            "extra": "head 11.3 µs, baseline 15.8 µs, noise 6.7%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 85.26,
            "unit": "% of baseline",
            "extra": "head 177.7 µs, baseline 208.4 µs, noise 5.1%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 87.71,
            "unit": "% of baseline",
            "extra": "head 1,695.2 µs, baseline 1,932.7 µs, noise 3.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 82.95,
            "unit": "% of baseline",
            "extra": "head 565.3 µs, baseline 681.5 µs, noise 8.1%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 82.45,
            "unit": "% of baseline",
            "extra": "head 4,159.1 µs, baseline 5,044.5 µs, noise 4.7%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 81.82,
            "unit": "% of baseline",
            "extra": "head 35,186.1 µs, baseline 43,001.8 µs, noise 6.0%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 68.83,
            "unit": "% of baseline",
            "extra": "head 0.6 µs, baseline 0.9 µs, noise 9.9%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 62.16,
            "unit": "% of baseline",
            "extra": "head 3.4 µs, baseline 5.4 µs, noise 6.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 60.04,
            "unit": "% of baseline",
            "extra": "head 33.0 µs, baseline 55.0 µs, noise 13.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ac64693ca972d7a92cde08188b6a703b780c958e",
          "message": "Skip rust-cache on self-hosted runners (#94)\n\nThe self-hosted runners now keep the cargo registry, git checkouts and an\nsccache cache on their node, shared by every (ephemeral) runner pod.\nRestoring Swatinem/rust-cache from GitHub's cache took ~2 min per job\nthere, and its save step would prune the shared registry. Keep it for\nGitHub-hosted runners only.\n\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-25T08:14:40-05:00",
          "tree_id": "983d1d9cd215f07193364eb9edefce4558baa6e9",
          "url": "https://github.com/thomasmatecki/rump/commit/ac64693ca972d7a92cde08188b6a703b780c958e"
        },
        "date": 1795613040635,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 24.11,
            "unit": "% of baseline",
            "extra": "head 614.8 µs, baseline 2,549.9 µs, noise 39.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/10000",
            "value": 18.82,
            "unit": "% of baseline",
            "extra": "head 5,254.0 µs, baseline 27,912.2 µs, noise 48.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/100000",
            "value": 25.03,
            "unit": "% of baseline",
            "extra": "head 52,051.2 µs, baseline 207,915.1 µs, noise 18.7%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 81.73,
            "unit": "% of baseline",
            "extra": "head 16.4 µs, baseline 20.1 µs, noise 33.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 66.54,
            "unit": "% of baseline",
            "extra": "head 175.9 µs, baseline 264.4 µs, noise 35.1%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 85.34,
            "unit": "% of baseline",
            "extra": "head 1,737.5 µs, baseline 2,036.0 µs, noise 4.7%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 73.44,
            "unit": "% of baseline",
            "extra": "head 578.2 µs, baseline 787.3 µs, noise 21.9%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 85.71,
            "unit": "% of baseline",
            "extra": "head 4,379.0 µs, baseline 5,109.2 µs, noise 0.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 74.63,
            "unit": "% of baseline",
            "extra": "head 35,959.4 µs, baseline 48,182.8 µs, noise 14.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 106.51,
            "unit": "% of baseline",
            "extra": "head 1.0 µs, baseline 0.9 µs, noise 5.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 61.5,
            "unit": "% of baseline",
            "extra": "head 3.5 µs, baseline 5.7 µs, noise 5.0%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 45.55,
            "unit": "% of baseline",
            "extra": "head 36.4 µs, baseline 79.8 µs, noise 41.9%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9e60d610690c02918927b2891b738fd002ae8711",
          "message": "Draw flame graphs of the instruction benchmarks (#93)\n\n* [ergonomics] Draw flame graphs of the instruction benchmarks\n\ngungraun draws a flame graph of each benchmark from its callgrind output,\nand against a baseline a differential one, red where functions grew and\nblue where they shrank: #91's inlining change would have shown as one red\nbar. The Instructions workflow uploads them as the `flamegraphs` artifact.\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs\n\n* [ergonomics] Bump the wiki for flame graphs\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs\n\n* [ergonomics] Show what moved in the Instructions summary\n\nA job summary can't embed the flame graph SVGs, so for each benchmark\nthat changed by 1% or more it shows the functions whose own count moved\nmost, from base's and head's callgrind profiles: the differential flame\ngraph in text. #91's would have read `RawTable::find` +30.7M,\n`post_at` -16.8M. scripts/callgrind-movers.py makes the table, and runs\nlocally on any two profiles.\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs\n\n* [ergonomics] Bump the wiki for callgrind-movers.py\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs\n\n* [ergonomics] Bump the wiki: #86, #88 and #91 are fixed\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs",
          "timestamp": "2026-11-25T08:25:41-05:00",
          "tree_id": "614bdb6bc815b3637acec260ded7fe671c8db6d6",
          "url": "https://github.com/thomasmatecki/rump/commit/9e60d610690c02918927b2891b738fd002ae8711"
        },
        "date": 1795613688496,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 26.98,
            "unit": "% of baseline",
            "extra": "head 617.7 µs, baseline 2,289.6 µs, noise 23.7%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/10000",
            "value": 22.49,
            "unit": "% of baseline",
            "extra": "head 5,374.5 µs, baseline 23,898.6 µs, noise 36.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/100000",
            "value": 26.48,
            "unit": "% of baseline",
            "extra": "head 52,008.0 µs, baseline 196,430.8 µs, noise 19.5%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 75.31,
            "unit": "% of baseline",
            "extra": "head 12.3 µs, baseline 16.3 µs, noise 3.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 83.74,
            "unit": "% of baseline",
            "extra": "head 183.6 µs, baseline 219.2 µs, noise 4.0%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 73.59,
            "unit": "% of baseline",
            "extra": "head 1,689.4 µs, baseline 2,295.7 µs, noise 9.9%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 71.33,
            "unit": "% of baseline",
            "extra": "head 548.1 µs, baseline 768.5 µs, noise 19.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 84.42,
            "unit": "% of baseline",
            "extra": "head 4,389.4 µs, baseline 5,199.5 µs, noise 7.0%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 80,
            "unit": "% of baseline",
            "extra": "head 36,767.4 µs, baseline 45,960.3 µs, noise 3.1%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 64.19,
            "unit": "% of baseline",
            "extra": "head 0.7 µs, baseline 1.0 µs, noise 19.7%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 62.99,
            "unit": "% of baseline",
            "extra": "head 3.4 µs, baseline 5.5 µs, noise 0.5%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 51.46,
            "unit": "% of baseline",
            "extra": "head 34.7 µs, baseline 67.4 µs, noise 21.9%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "da9941c4aaf0b49005a8f8cd3c3dc78cdc087259",
          "message": "Let a MATCH send fields by id, from a client cache of them (#80)\n\n* Return execute's response instead of passing it to a callback\n\nDESCRIBE now replies with Described, an owned copy of the schema taken\nunder its read lock, so no response borrows the lock or the Arc<Space>\na session's `DESCRIBE <name>` looks up. Space::execute and\nSession::execute return a Result; the console prints it and the\nnetwork encodes it. MATCH still borrows its documents, which live as\nlong as the space.\n\nFixes #74\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* Send attribute ids, the space's epoch and an INSERT's new attributes\n\nSo a client can cache a space's field ids (#51): DESCRIBE's attributes\ncarry their ids and the space's epoch, Welcome carries the epoch of the\nsession's space, and Inserted lists the attributes the INSERT added,\nwith their ids. The epoch is random per Space, so one recreated under\nthe same name, e.g. after a restart, tells a client its ids are stale.\nAll of it is new fields at the ends of tables: older peers ignore them.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* Store the schema by id, and let DESCRIBE ask from an id on\n\nThe schema keeps each attribute's name and type at its id's index too,\nso `Schema::since(from)` is a slice: the attributes a client that knows\nthe ids before `from` is missing. `Describe.from` (0 from text and older\nclients) asks for them, and `Described` lists them in id order. The\nconsole and the client still print DESCRIBE by name.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* Let a MATCH send fields by id, from a client cache of them\n\nA Match may carry `by_id` fields, with the `epoch` of the space their\nids are from. The space checks the epoch (else StaleSchema), finds each\nid in its by-id table without hashing the name (else UnknownField), and\ntype-checks it as it does a name. Protocol version 2: an older server\nwould ignore `by_id`, so a client sends it only on a version-2\nconnection.\n\nThe client's Connection keeps a SchemaCache of the session space's ids:\nfrom Welcome's epoch and a DESCRIBE when it connects, then from each\nInserted.added. A MATCH sends the fields it knows by id. On StaleSchema,\nas after a restart, it learns the ids again and resends by name.\n\nINSERT still sends names: its terms are mostly on fields new to the\nschema, and ids there can follow.\n\nFixes #51\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS\n\n* Keep protocol version 1 for MATCH by id\n\nrump is pre-release, so wire changes don't raise PROTOCOL_VERSION or gate\nfeatures on the negotiated version. BY_ID_VERSION goes, and a client\nsends fields by id whenever the server's Welcome has given an epoch.\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs\n\n* Refactor\n\n* [readability] Drop the no-epoch case from the client's id cache\n\nrump is pre-release until 1.0.0, so a client needn't handle a server that\nsends no epoch. Every Welcome has one: connect always learns the ids, and\nuses_ids and SchemaCache::by_id's epoch == 0 check go.\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs\n\n* [readability] Split Request out of Command: names or ids per field\n\nCommand is now only what the text says: MATCH has names, DESCRIBE has\nno `from`. Request, in core/request.rs, is what a client sends and the\nserver runs. Each MATCH field is a FieldRef, a name or an id, with the\nepoch the ids are from. The client binds a MATCH through its id cache;\nthe console and other commands convert with Request::from. On the\nserver, Space::bind is the one place names become ids. The wire format\nis unchanged: encode splits fields by name and by id into Match's two\nvectors, and decode joins them, names first.\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs\n\n* [readability] Name Match's two lists fields and id_fields\n\n`assignment` was only the fields by name, and `by_id` said how its\nfields are keyed rather than what they are. The assignment is both\nlists together, as Match's doc now says.\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs",
          "timestamp": "2026-11-26T12:12:36-05:00",
          "tree_id": "48f846355bedb58109d710f843160af2e8540c99",
          "url": "https://github.com/thomasmatecki/rump/commit/da9941c4aaf0b49005a8f8cd3c3dc78cdc087259"
        },
        "date": 1795713641519,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 34.68,
            "unit": "% of baseline",
            "extra": "head 603.6 µs, baseline 1,740.4 µs, noise 2.5%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/10000",
            "value": 28.03,
            "unit": "% of baseline",
            "extra": "head 4,960.4 µs, baseline 17,697.1 µs, noise 0.2%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/100000",
            "value": 28.82,
            "unit": "% of baseline",
            "extra": "head 49,371.6 µs, baseline 171,313.1 µs, noise 4.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 75.4,
            "unit": "% of baseline",
            "extra": "head 11.9 µs, baseline 15.8 µs, noise 8.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 87.51,
            "unit": "% of baseline",
            "extra": "head 175.7 µs, baseline 200.8 µs, noise 1.9%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 87.92,
            "unit": "% of baseline",
            "extra": "head 1,655.3 µs, baseline 1,882.7 µs, noise 0.9%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 80.7,
            "unit": "% of baseline",
            "extra": "head 528.2 µs, baseline 654.5 µs, noise 4.9%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 86.51,
            "unit": "% of baseline",
            "extra": "head 4,225.8 µs, baseline 4,884.8 µs, noise 3.5%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 84.14,
            "unit": "% of baseline",
            "extra": "head 34,825.3 µs, baseline 41,388.0 µs, noise 0.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 72.36,
            "unit": "% of baseline",
            "extra": "head 0.6 µs, baseline 0.9 µs, noise 1.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 71.77,
            "unit": "% of baseline",
            "extra": "head 3.7 µs, baseline 5.2 µs, noise 0.1%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 68.47,
            "unit": "% of baseline",
            "extra": "head 35.1 µs, baseline 51.3 µs, noise 3.9%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c3e104cd03dfa7cc5859fd17059f1fe9f8c3f8eb",
          "message": "[readability] Use field for a schema's dimensions, attribute for a key=value (#97)\n\n\"Field\" meant both a space's typed dimension (FieldId, the errors,\nDESCRIBE) and one key=value of a document or assignment (the wire's\nField table, Document.fields); \"attribute\" meant the dimension too\n(schema::Attribute, wire::Attribute). Now:\n\n- field: a typed dimension of a space's schema, what a term tests and\n  an assignment gives values, as in Elasticsearch or SQL. FieldId,\n  FieldRef, NoSuchField and UnknownField keep their names.\n  schema::Attribute is schema::Field, and the old schema::Field, a\n  second type for a field's id and type, is gone: Schema::by_name\n  gives the pair, beside by_id. wire::Attribute is wire::Field, its\n  AttributeType is FieldType, and Described.attributes is fields.\n- attribute: one key=value of a document or assignment, as in HTML or\n  OpenTelemetry. wire::Field and IdField are Attribute and IdAttribute;\n  Document.fields and Match.fields / id_fields are attributes /\n  id_attributes. DuplicateField is DuplicateAttribute (\"document\n  repeats attribute\"). The command grammar's identifier rule is Name,\n  and its key=value rules are Attribute and OwnedAttribute.\n\nUser-visible: type errors say \"field age is integer, not string\";\nDecodeError says \"attribute id has no value\". DESCRIBE still prints\n`fields={…}`.\n\nAlso fixes docs/boolean_expr.md, which said a document satisfies an\nexpression (only an assignment does), and KeyValue's docs, which called\none key=value a dimension.\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs",
          "timestamp": "2026-11-27T13:50:34-05:00",
          "tree_id": "798cf075edcd30ecf52d7b29edea675492de2e61",
          "url": "https://github.com/thomasmatecki/rump/commit/c3e104cd03dfa7cc5859fd17059f1fe9f8c3f8eb"
        },
        "date": 1795805968147,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 33.95,
            "unit": "% of baseline",
            "extra": "head 767.0 µs, baseline 2,259.2 µs, noise 49.7%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/10000",
            "value": 30.19,
            "unit": "% of baseline",
            "extra": "head 5,981.1 µs, baseline 19,812.1 µs, noise 22.2%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/100000",
            "value": 36.66,
            "unit": "% of baseline",
            "extra": "head 72,049.9 µs, baseline 196,526.3 µs, noise 19.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 91.42,
            "unit": "% of baseline",
            "extra": "head 15.8 µs, baseline 17.3 µs, noise 27.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 128.95,
            "unit": "% of baseline",
            "extra": "head 337.2 µs, baseline 261.5 µs, noise 41.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 88.63,
            "unit": "% of baseline",
            "extra": "head 2,034.9 µs, baseline 2,296.0 µs, noise 39.0%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 71.1,
            "unit": "% of baseline",
            "extra": "head 534.0 µs, baseline 751.1 µs, noise 12.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 127.37,
            "unit": "% of baseline",
            "extra": "head 6,865.5 µs, baseline 5,390.3 µs, noise 17.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 83.63,
            "unit": "% of baseline",
            "extra": "head 42,609.9 µs, baseline 50,953.5 µs, noise 26.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 119.62,
            "unit": "% of baseline",
            "extra": "head 1.2 µs, baseline 1.0 µs, noise 26.0%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 78.16,
            "unit": "% of baseline",
            "extra": "head 4.6 µs, baseline 5.9 µs, noise 24.1%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 72.17,
            "unit": "% of baseline",
            "extra": "head 42.9 µs, baseline 59.4 µs, noise 26.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          }
        ]
      },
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
          "id": "da4d05a82bd29aaeda6c0635eb052fda343ae566",
          "message": "Update devcontainer",
          "timestamp": "2026-11-27T18:53:43Z",
          "tree_id": "c24940f04f2df5cbe817905283f9e5257f2ec369",
          "url": "https://github.com/thomasmatecki/rump/commit/da4d05a82bd29aaeda6c0635eb052fda343ae566"
        },
        "date": 1795806164894,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 29.28,
            "unit": "% of baseline",
            "extra": "head 651.1 µs, baseline 2,223.5 µs, noise 26.5%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/10000",
            "value": 24.93,
            "unit": "% of baseline",
            "extra": "head 5,326.0 µs, baseline 21,367.3 µs, noise 23.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/100000",
            "value": 25.06,
            "unit": "% of baseline",
            "extra": "head 51,238.6 µs, baseline 204,435.7 µs, noise 22.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 74.1,
            "unit": "% of baseline",
            "extra": "head 14.1 µs, baseline 19.0 µs, noise 13.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 81.28,
            "unit": "% of baseline",
            "extra": "head 231.6 µs, baseline 285.0 µs, noise 21.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 89.79,
            "unit": "% of baseline",
            "extra": "head 1,957.3 µs, baseline 2,179.9 µs, noise 10.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 97.76,
            "unit": "% of baseline",
            "extra": "head 721.8 µs, baseline 738.3 µs, noise 0.5%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 73.15,
            "unit": "% of baseline",
            "extra": "head 4,775.7 µs, baseline 6,528.3 µs, noise 4.2%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 80.9,
            "unit": "% of baseline",
            "extra": "head 40,250.1 µs, baseline 49,755.0 µs, noise 0.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 72.73,
            "unit": "% of baseline",
            "extra": "head 0.7 µs, baseline 1.0 µs, noise 7.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 59.13,
            "unit": "% of baseline",
            "extra": "head 4.3 µs, baseline 7.3 µs, noise 39.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 63.91,
            "unit": "% of baseline",
            "extra": "head 41.2 µs, baseline 64.5 µs, noise 23.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "bbfb4c4a74c88fbbc2c954dc0a8fa9c2f3947d08",
          "message": "[ergonomics] Run Bench compare on every pull request (#99)",
          "timestamp": "2026-11-27T22:22:15Z",
          "tree_id": "6edc28cf0f6fbf101e78afa8f856c89b3caa3d0a",
          "url": "https://github.com/thomasmatecki/rump/commit/bbfb4c4a74c88fbbc2c954dc0a8fa9c2f3947d08"
        },
        "date": 1795818757651,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 22.15,
            "unit": "% of baseline",
            "extra": "head 631.9 µs, baseline 2,853.1 µs, noise 55.1%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/10000",
            "value": 21.45,
            "unit": "% of baseline",
            "extra": "head 5,422.4 µs, baseline 25,281.6 µs, noise 48.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/100000",
            "value": 26.07,
            "unit": "% of baseline",
            "extra": "head 54,353.8 µs, baseline 208,509.5 µs, noise 25.9%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 58.32,
            "unit": "% of baseline",
            "extra": "head 12.1 µs, baseline 20.8 µs, noise 38.5%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 82.7,
            "unit": "% of baseline",
            "extra": "head 181.6 µs, baseline 219.6 µs, noise 8.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 72.42,
            "unit": "% of baseline",
            "extra": "head 1,840.2 µs, baseline 2,541.0 µs, noise 34.7%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 65.3,
            "unit": "% of baseline",
            "extra": "head 579.5 µs, baseline 887.4 µs, noise 39.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 78.3,
            "unit": "% of baseline",
            "extra": "head 4,317.0 µs, baseline 5,513.3 µs, noise 16.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 63.53,
            "unit": "% of baseline",
            "extra": "head 38,244.8 µs, baseline 60,200.8 µs, noise 44.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 63.08,
            "unit": "% of baseline",
            "extra": "head 0.7 µs, baseline 1.0 µs, noise 20.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 65.37,
            "unit": "% of baseline",
            "extra": "head 3.9 µs, baseline 6.0 µs, noise 19.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 59.87,
            "unit": "% of baseline",
            "extra": "head 40.3 µs, baseline 67.3 µs, noise 26.1%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "adb1e7a2f29efe8d64a625b9edffa48dd640370b",
          "message": "[performance] [ergonomics] Build Bench compare's executables once (#100)\n\n* [performance] [ergonomics] Build Bench compare's executables once\n\nEach group's matrix job built base's and head's bench executables\nitself: 85 s of building and 40-60 s of toolchain install per group, the\nsame two binaries every time, and a build could share a node with\nanother group's measurements. Now a build job builds both once and\nuploads them, and each group's job downloads and runs them, with no\ncheckout, toolchain or cargo. CRITERION_HOME says where results go.\n\nNothing targets the build machine's CPU, so the executables run on any\nrunner from the image.\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs\n\n* [readability] Say how noisy Bench compare's runners measured\n\nThe comment from #99 said a job's noise was a few percent, from local\nruns. On the CI runners, #99's and #100's runs compared identical code\nand showed -11% to +40%, with base-vs-base noise of 1% to 62%.\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs",
          "timestamp": "2026-11-27T20:07:00-05:00",
          "tree_id": "95b35d7fba933dddc41d98ccd8a1626a949dbe2c",
          "url": "https://github.com/thomasmatecki/rump/commit/adb1e7a2f29efe8d64a625b9edffa48dd640370b"
        },
        "date": 1795828640186,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 18.15,
            "unit": "% of baseline",
            "extra": "head 670.6 µs, baseline 3,695.8 µs, noise 7.2%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/10000",
            "value": 18,
            "unit": "% of baseline",
            "extra": "head 5,846.0 µs, baseline 32,471.0 µs, noise 37.2%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/100000",
            "value": 19.31,
            "unit": "% of baseline",
            "extra": "head 63,311.8 µs, baseline 327,929.3 µs, noise 37.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 75.02,
            "unit": "% of baseline",
            "extra": "head 15.3 µs, baseline 20.3 µs, noise 27.9%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 70.6,
            "unit": "% of baseline",
            "extra": "head 231.9 µs, baseline 328.5 µs, noise 25.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 87.51,
            "unit": "% of baseline",
            "extra": "head 2,517.6 µs, baseline 2,876.8 µs, noise 54.2%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 76.16,
            "unit": "% of baseline",
            "extra": "head 626.3 µs, baseline 822.3 µs, noise 10.5%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 73.8,
            "unit": "% of baseline",
            "extra": "head 5,094.6 µs, baseline 6,903.3 µs, noise 30.2%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 94.35,
            "unit": "% of baseline",
            "extra": "head 55,397.2 µs, baseline 58,713.3 µs, noise 41.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 78.9,
            "unit": "% of baseline",
            "extra": "head 1.0 µs, baseline 1.3 µs, noise 88.9%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 63.35,
            "unit": "% of baseline",
            "extra": "head 5.6 µs, baseline 8.8 µs, noise 88.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 80.88,
            "unit": "% of baseline",
            "extra": "head 73.6 µs, baseline 91.0 µs, noise 44.1%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          }
        ]
      },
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
          "id": "88f3a6932d068686a6b8647faff71062f44a0603",
          "message": "Merge remote-tracking branch 'origin/main'",
          "timestamp": "2026-11-28T01:08:48Z",
          "tree_id": "eccd8f1e40b9010b664190f166124b44c11d0f5a",
          "url": "https://github.com/thomasmatecki/rump/commit/88f3a6932d068686a6b8647faff71062f44a0603"
        },
        "date": 1795828772015,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 27.07,
            "unit": "% of baseline",
            "extra": "head 739.3 µs, baseline 2,731.1 µs, noise 44.9%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/10000",
            "value": 25.56,
            "unit": "% of baseline",
            "extra": "head 6,658.0 µs, baseline 26,050.3 µs, noise 41.1%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/100000",
            "value": 27.94,
            "unit": "% of baseline",
            "extra": "head 74,515.5 µs, baseline 266,679.2 µs, noise 30.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 67.91,
            "unit": "% of baseline",
            "extra": "head 13.7 µs, baseline 20.1 µs, noise 7.1%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 78.29,
            "unit": "% of baseline",
            "extra": "head 203.3 µs, baseline 259.7 µs, noise 15.2%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 113.26,
            "unit": "% of baseline",
            "extra": "head 2,905.8 µs, baseline 2,565.5 µs, noise 30.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 71.37,
            "unit": "% of baseline",
            "extra": "head 682.5 µs, baseline 956.4 µs, noise 37.2%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 97.57,
            "unit": "% of baseline",
            "extra": "head 5,544.9 µs, baseline 5,683.1 µs, noise 4.7%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 101.08,
            "unit": "% of baseline",
            "extra": "head 54,249.2 µs, baseline 53,668.0 µs, noise 23.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 55.87,
            "unit": "% of baseline",
            "extra": "head 0.8 µs, baseline 1.4 µs, noise 44.0%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 72.28,
            "unit": "% of baseline",
            "extra": "head 5.2 µs, baseline 7.2 µs, noise 6.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 75.37,
            "unit": "% of baseline",
            "extra": "head 67.0 µs, baseline 88.8 µs, noise 46.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          }
        ]
      },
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
          "id": "5dc82db0cf5c152fa1a9040900a2d8ce640e493e",
          "message": "update gitignore",
          "timestamp": "2026-11-28T01:09:18Z",
          "tree_id": "8dcd94803d4b3505192bb6bc80d90ab14015a438",
          "url": "https://github.com/thomasmatecki/rump/commit/5dc82db0cf5c152fa1a9040900a2d8ce640e493e"
        },
        "date": 1795829210309,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 32.09,
            "unit": "% of baseline",
            "extra": "head 569.2 µs, baseline 1,773.9 µs, noise 3.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/10000",
            "value": 28.05,
            "unit": "% of baseline",
            "extra": "head 4,865.9 µs, baseline 17,344.7 µs, noise 8.7%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/100000",
            "value": 28.35,
            "unit": "% of baseline",
            "extra": "head 49,031.7 µs, baseline 172,952.7 µs, noise 4.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 76.33,
            "unit": "% of baseline",
            "extra": "head 11.7 µs, baseline 15.3 µs, noise 0.0%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 84.26,
            "unit": "% of baseline",
            "extra": "head 175.8 µs, baseline 208.6 µs, noise 2.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 83.04,
            "unit": "% of baseline",
            "extra": "head 1,630.9 µs, baseline 1,964.0 µs, noise 1.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 74.58,
            "unit": "% of baseline",
            "extra": "head 531.0 µs, baseline 711.9 µs, noise 14.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 83.52,
            "unit": "% of baseline",
            "extra": "head 4,136.8 µs, baseline 4,953.0 µs, noise 2.5%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 81.01,
            "unit": "% of baseline",
            "extra": "head 34,670.2 µs, baseline 42,797.9 µs, noise 3.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 67.68,
            "unit": "% of baseline",
            "extra": "head 0.6 µs, baseline 0.9 µs, noise 0.9%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 63.61,
            "unit": "% of baseline",
            "extra": "head 3.5 µs, baseline 5.4 µs, noise 5.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 64.65,
            "unit": "% of baseline",
            "extra": "head 34.7 µs, baseline 53.7 µs, noise 2.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "138127af9ca44efa4296edf12fe54720cc275537",
          "message": "[performance] [readability] Keep every line's cursors in one buffer (#98)\n\n* [performance] [readability] Keep every line's cursors in one buffer\n\nA field with several values used to be a MatchLine::Merged, with its\nown Vec of cursors from a CursorPool; a one-value field was a Single.\nNow every line is a run in MatchList's one cursor buffer, and its Slot\nsays which run (start..end, u32s). A field with several values takes\nseveral cursors but one slot, so it still counts once toward k.\n\nMatchLine, CursorPool and MatchIter's lists scratch go. Line moves are\nfunctions over a run of cursors, with a fast path for a run of one.\nSlot shrinks from 16 bytes to 12, and a merged line reaches its lists\nin one hop rather than two. Adds a property test for merged lines\nagainst brute force.\n\nInstructions (callgrind) on match_iter: -2% to -10% on every case.\nWall clock, A/B/A against main: -1% to -13%, except hot/10000 +1.8%.\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs\n\n* Cleanup",
          "timestamp": "2026-11-27T21:43:52-05:00",
          "tree_id": "6b37d2bd69616a7293e1d68d8b6b819f90240b19",
          "url": "https://github.com/thomasmatecki/rump/commit/138127af9ca44efa4296edf12fe54720cc275537"
        },
        "date": 1795834350539,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 32.56,
            "unit": "% of baseline",
            "extra": "head 571.9 µs, baseline 1,756.6 µs, noise 2.0%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/10000",
            "value": 29.09,
            "unit": "% of baseline",
            "extra": "head 5,045.6 µs, baseline 17,346.5 µs, noise 2.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/100000",
            "value": 28.61,
            "unit": "% of baseline",
            "extra": "head 49,486.4 µs, baseline 172,953.8 µs, noise 5.5%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 83.37,
            "unit": "% of baseline",
            "extra": "head 12.8 µs, baseline 15.4 µs, noise 5.5%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 85.68,
            "unit": "% of baseline",
            "extra": "head 182.0 µs, baseline 212.4 µs, noise 1.2%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 86.04,
            "unit": "% of baseline",
            "extra": "head 1,730.1 µs, baseline 2,010.8 µs, noise 1.7%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 76.33,
            "unit": "% of baseline",
            "extra": "head 509.2 µs, baseline 667.1 µs, noise 5.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 80.29,
            "unit": "% of baseline",
            "extra": "head 4,026.5 µs, baseline 5,015.2 µs, noise 0.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 79.89,
            "unit": "% of baseline",
            "extra": "head 34,994.4 µs, baseline 43,803.6 µs, noise 3.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 64.51,
            "unit": "% of baseline",
            "extra": "head 0.6 µs, baseline 0.9 µs, noise 4.5%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 65.81,
            "unit": "% of baseline",
            "extra": "head 3.6 µs, baseline 5.5 µs, noise 3.0%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 70.49,
            "unit": "% of baseline",
            "extra": "head 38.3 µs, baseline 54.3 µs, noise 13.2%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1cc45561ff45b3671fe8757387d0644897a7b268",
          "message": "Rename (#101)",
          "timestamp": "2026-11-27T22:01:51-05:00",
          "tree_id": "982d45a5562efabcda76e979e171de875462d66d",
          "url": "https://github.com/thomasmatecki/rump/commit/1cc45561ff45b3671fe8757387d0644897a7b268"
        },
        "date": 1795835820723,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 26.54,
            "unit": "% of baseline",
            "extra": "head 631.0 µs, baseline 2,377.8 µs, noise 38.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/10000",
            "value": 30.25,
            "unit": "% of baseline",
            "extra": "head 6,362.7 µs, baseline 21,035.8 µs, noise 28.2%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/100000",
            "value": 27.86,
            "unit": "% of baseline",
            "extra": "head 60,043.2 µs, baseline 215,481.3 µs, noise 15.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 39.06,
            "unit": "% of baseline",
            "extra": "head 13.3 µs, baseline 34.1 µs, noise 10.5%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 102.73,
            "unit": "% of baseline",
            "extra": "head 256.8 µs, baseline 249.9 µs, noise 0.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 84.89,
            "unit": "% of baseline",
            "extra": "head 1,856.5 µs, baseline 2,186.9 µs, noise 14.1%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 58.22,
            "unit": "% of baseline",
            "extra": "head 567.0 µs, baseline 973.8 µs, noise 16.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 67.07,
            "unit": "% of baseline",
            "extra": "head 5,089.9 µs, baseline 7,589.3 µs, noise 17.9%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 73.43,
            "unit": "% of baseline",
            "extra": "head 37,226.1 µs, baseline 50,695.6 µs, noise 24.0%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 50.96,
            "unit": "% of baseline",
            "extra": "head 0.8 µs, baseline 1.5 µs, noise 78.2%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 64.57,
            "unit": "% of baseline",
            "extra": "head 4.7 µs, baseline 7.2 µs, noise 34.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 64.67,
            "unit": "% of baseline",
            "extra": "head 39.8 µs, baseline 61.6 µs, noise 12.1%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "aa41dcbd783fc821b84a61689f6f478145a9dbe3",
          "message": "[readability] Refill MatchList in place, dropping Lines (#102)\n\nMatchIter now clears, refills and sorts its one MatchList for each\nbucket, instead of taking it apart into a Lines, refilling that and\nbuilding a new MatchList from it. Lines, into_lines, the mem::take and\nMatchIter's two capacity fields go: MatchIter::new sizes the MatchList\nonce, and clear keeps its memory.\n\nBetween clear and sort the list is unsorted; next debug-asserts that no\nexhausted line is left at the end, which only an unsorted list has.\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs",
          "timestamp": "2026-11-27T22:23:30-05:00",
          "tree_id": "80dcf3304f51c43faecb25d25e58fa8d2b2562b7",
          "url": "https://github.com/thomasmatecki/rump/commit/aa41dcbd783fc821b84a61689f6f478145a9dbe3"
        },
        "date": 1795836959535,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 27.38,
            "unit": "% of baseline",
            "extra": "head 678.6 µs, baseline 2,478.5 µs, noise 2.0%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/10000",
            "value": 26.43,
            "unit": "% of baseline",
            "extra": "head 7,406.2 µs, baseline 28,026.0 µs, noise 11.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/100000",
            "value": 23.48,
            "unit": "% of baseline",
            "extra": "head 58,348.5 µs, baseline 248,522.5 µs, noise 21.7%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 63.85,
            "unit": "% of baseline",
            "extra": "head 18.8 µs, baseline 29.4 µs, noise 16.2%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 81.31,
            "unit": "% of baseline",
            "extra": "head 224.1 µs, baseline 275.6 µs, noise 14.9%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 90.39,
            "unit": "% of baseline",
            "extra": "head 2,777.4 µs, baseline 3,072.6 µs, noise 12.2%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 82.64,
            "unit": "% of baseline",
            "extra": "head 675.4 µs, baseline 817.3 µs, noise 24.2%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 82.99,
            "unit": "% of baseline",
            "extra": "head 5,878.7 µs, baseline 7,083.7 µs, noise 10.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 84.1,
            "unit": "% of baseline",
            "extra": "head 55,892.3 µs, baseline 66,462.1 µs, noise 2.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 57.75,
            "unit": "% of baseline",
            "extra": "head 0.8 µs, baseline 1.4 µs, noise 7.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 84.6,
            "unit": "% of baseline",
            "extra": "head 6.5 µs, baseline 7.7 µs, noise 29.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 64.32,
            "unit": "% of baseline",
            "extra": "head 58.0 µs, baseline 90.1 µs, noise 20.5%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "feecea44b1ae7c58b5e095001dac6e518fd2dd39",
          "message": "Add the BETWEEN operator to the expression grammar (#103)\n\n`f BETWEEN lo AND hi` is the single term `f ∈ [lo, hi]`, both ends\nincluded, and `f NOT BETWEEN lo AND hi` is `f ∉ [lo, hi]`. Unlike\n`f >= lo AND f <= hi`, one value of `f` must be in the range, and it is\none term that posts a handful of blocks. Reversed bounds are `f ∈ {}`;\nstring or boolean bounds are CannotOrderString / CannotOrderBoolean.\nBETWEEN becomes a reserved keyword in both grammars.\n\nFixes #48\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs",
          "timestamp": "2026-11-27T22:29:36-05:00",
          "tree_id": "2ea07f5a2cc5b206abadb2cb004add8f112b0007",
          "url": "https://github.com/thomasmatecki/rump/commit/feecea44b1ae7c58b5e095001dac6e518fd2dd39"
        },
        "date": 1795837249445,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 37.29,
            "unit": "% of baseline",
            "extra": "head 952.2 µs, baseline 2,553.5 µs, noise 28.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/10000",
            "value": 33.31,
            "unit": "% of baseline",
            "extra": "head 8,680.1 µs, baseline 26,061.1 µs, noise 27.1%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/100000",
            "value": 29.68,
            "unit": "% of baseline",
            "extra": "head 80,564.3 µs, baseline 271,475.1 µs, noise 6.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 65.36,
            "unit": "% of baseline",
            "extra": "head 17.0 µs, baseline 26.0 µs, noise 42.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 87.54,
            "unit": "% of baseline",
            "extra": "head 218.9 µs, baseline 250.1 µs, noise 11.7%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 92.73,
            "unit": "% of baseline",
            "extra": "head 2,123.7 µs, baseline 2,290.1 µs, noise 8.9%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 98.97,
            "unit": "% of baseline",
            "extra": "head 805.8 µs, baseline 814.2 µs, noise 11.0%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 85.34,
            "unit": "% of baseline",
            "extra": "head 5,006.0 µs, baseline 5,866.2 µs, noise 2.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 79.23,
            "unit": "% of baseline",
            "extra": "head 41,325.2 µs, baseline 52,161.9 µs, noise 0.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 65.52,
            "unit": "% of baseline",
            "extra": "head 0.7 µs, baseline 1.0 µs, noise 0.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 81.31,
            "unit": "% of baseline",
            "extra": "head 7.2 µs, baseline 8.9 µs, noise 35.7%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 47.9,
            "unit": "% of baseline",
            "extra": "head 41.8 µs, baseline 87.2 µs, noise 0.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9cfbf77be89b8c7d7ecf6742de5e88e5b30e56e0",
          "message": "[performance] Look up only repeated keys at ordinals past 0 (#106)\n\nThe index kept one max_ordinal, so a single conjunction repeating one\nkey made every query look every key-value up at ordinal 1 too. Track\nthe top ordinal per key instead, in the same per-key map as the range\nshift mask (now `spreads: HashMap<K, KeySpread>`), so a query makes one\nlookup per key-value for both, and none while no key has a range or a\nrepeat.\n\nFixes #95\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs",
          "timestamp": "2026-11-27T22:52:18-05:00",
          "tree_id": "280ea00ea98bb1a206cc19ba3bed6daa3c54b0a3",
          "url": "https://github.com/thomasmatecki/rump/commit/9cfbf77be89b8c7d7ecf6742de5e88e5b30e56e0"
        },
        "date": 1795838454115,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 33.26,
            "unit": "% of baseline",
            "extra": "head 599.8 µs, baseline 1,803.1 µs, noise 1.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/10000",
            "value": 27.76,
            "unit": "% of baseline",
            "extra": "head 4,979.0 µs, baseline 17,935.3 µs, noise 0.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/100000",
            "value": 27.76,
            "unit": "% of baseline",
            "extra": "head 49,555.1 µs, baseline 178,486.4 µs, noise 2.2%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 61.66,
            "unit": "% of baseline",
            "extra": "head 10.0 µs, baseline 16.2 µs, noise 11.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 69.31,
            "unit": "% of baseline",
            "extra": "head 163.3 µs, baseline 235.6 µs, noise 20.0%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 78.59,
            "unit": "% of baseline",
            "extra": "head 1,548.8 µs, baseline 1,970.8 µs, noise 1.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 70.42,
            "unit": "% of baseline",
            "extra": "head 478.5 µs, baseline 679.5 µs, noise 2.5%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 73.83,
            "unit": "% of baseline",
            "extra": "head 3,786.2 µs, baseline 5,128.6 µs, noise 7.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 76.97,
            "unit": "% of baseline",
            "extra": "head 32,587.9 µs, baseline 42,336.9 µs, noise 0.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 57.53,
            "unit": "% of baseline",
            "extra": "head 0.5 µs, baseline 0.9 µs, noise 3.2%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 52.87,
            "unit": "% of baseline",
            "extra": "head 3.4 µs, baseline 6.4 µs, noise 28.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 66.36,
            "unit": "% of baseline",
            "extra": "head 35.4 µs, baseline 53.3 µs, noise 1.2%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f06ab9b0e3026b7588f8fb0b253f918c47eae73d",
          "message": "[performance] Let an INSERT send its terms by id, as a MATCH does (#104)\n\nA wire Term names its field by `key` or by `id`, exactly one, and Insert\ncarries the `epoch` the ids are from. `id` sits beside `key` rather than\nat the end of the table: at the end, every term by id needs the longest\nvtable, and an INSERT by id came out larger than by name.\n\nRequest::Insert's expression is keyed by FieldRef<String>, a name or an\nid, as MATCH's attributes are FieldRef<&str>. The space checks the ids as\nit does a MATCH's (epoch, else StaleSchema; Schema::by_id, else\nUnknownField; the schema's type) and maps the names as before. The\nclient's SchemaCache sends each term it knows by id, and Connection's\nStaleSchema retry maps them back to names, learns the ids again and\nresends. Documents stay by name, since a MATCH returns them as written.\n\nFixes #78\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs",
          "timestamp": "2026-11-28T10:09:09-05:00",
          "tree_id": "38fc8ef45577b5013fc35f7cc844d81496a50835",
          "url": "https://github.com/thomasmatecki/rump/commit/f06ab9b0e3026b7588f8fb0b253f918c47eae73d"
        },
        "date": 1795879086567,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 31.45,
            "unit": "% of baseline",
            "extra": "head 557.0 µs, baseline 1,770.7 µs, noise 6.5%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/10000",
            "value": 29.07,
            "unit": "% of baseline",
            "extra": "head 4,953.1 µs, baseline 17,036.0 µs, noise 3.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/100000",
            "value": 29.01,
            "unit": "% of baseline",
            "extra": "head 49,655.2 µs, baseline 171,179.5 µs, noise 2.7%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 63.51,
            "unit": "% of baseline",
            "extra": "head 10.0 µs, baseline 15.8 µs, noise 6.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 74.45,
            "unit": "% of baseline",
            "extra": "head 162.6 µs, baseline 218.5 µs, noise 8.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 77.18,
            "unit": "% of baseline",
            "extra": "head 1,511.8 µs, baseline 1,958.8 µs, noise 0.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 71.84,
            "unit": "% of baseline",
            "extra": "head 476.6 µs, baseline 663.3 µs, noise 0.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 76.77,
            "unit": "% of baseline",
            "extra": "head 3,805.0 µs, baseline 4,956.3 µs, noise 1.0%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 77.47,
            "unit": "% of baseline",
            "extra": "head 32,609.0 µs, baseline 42,093.0 µs, noise 0.2%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 55.25,
            "unit": "% of baseline",
            "extra": "head 0.5 µs, baseline 0.9 µs, noise 1.9%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 59.79,
            "unit": "% of baseline",
            "extra": "head 3.2 µs, baseline 5.4 µs, noise 2.2%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 64.93,
            "unit": "% of baseline",
            "extra": "head 34.6 µs, baseline 53.3 µs, noise 0.5%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e99b554df1b24c88705f5fb37c9d60cab9f7bffb",
          "message": "Add tracing Throughout (#107)\n\n* Add tracing throughought\n\n* less verbose",
          "timestamp": "2026-11-28T22:21:47-05:00",
          "tree_id": "ea14e3f1548b7872a52e84a45983536dbaa8fecf",
          "url": "https://github.com/thomasmatecki/rump/commit/e99b554df1b24c88705f5fb37c9d60cab9f7bffb"
        },
        "date": 1795923045384,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 33.14,
            "unit": "% of baseline",
            "extra": "head 574.3 µs, baseline 1,733.1 µs, noise 3.1%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/10000",
            "value": 29.36,
            "unit": "% of baseline",
            "extra": "head 5,000.7 µs, baseline 17,034.1 µs, noise 2.7%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/100000",
            "value": 29.01,
            "unit": "% of baseline",
            "extra": "head 49,889.9 µs, baseline 171,990.0 µs, noise 8.2%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 59.8,
            "unit": "% of baseline",
            "extra": "head 12.1 µs, baseline 20.3 µs, noise 41.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 88.34,
            "unit": "% of baseline",
            "extra": "head 187.7 µs, baseline 212.5 µs, noise 3.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 85.26,
            "unit": "% of baseline",
            "extra": "head 1,668.8 µs, baseline 1,957.2 µs, noise 0.7%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 72.31,
            "unit": "% of baseline",
            "extra": "head 512.4 µs, baseline 708.6 µs, noise 12.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 74.07,
            "unit": "% of baseline",
            "extra": "head 4,086.2 µs, baseline 5,516.2 µs, noise 20.7%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 83.34,
            "unit": "% of baseline",
            "extra": "head 35,114.2 µs, baseline 42,131.4 µs, noise 1.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 56.14,
            "unit": "% of baseline",
            "extra": "head 0.5 µs, baseline 0.9 µs, noise 10.9%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 64.42,
            "unit": "% of baseline",
            "extra": "head 3.5 µs, baseline 5.4 µs, noise 4.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 66.02,
            "unit": "% of baseline",
            "extra": "head 34.4 µs, baseline 52.2 µs, noise 3.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "fc98c13c03311f854b8d3f2c71176982bb97ca83",
          "message": "Update comments (#112)\n\n* Update comments\n\n* reorg",
          "timestamp": "2026-11-29T16:46:30Z",
          "tree_id": "917b73b088f2ab88a7b5399179d05a4544626f88",
          "url": "https://github.com/thomasmatecki/rump/commit/fc98c13c03311f854b8d3f2c71176982bb97ca83"
        },
        "date": 1795971413681,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 32.3,
            "unit": "% of baseline",
            "extra": "head 614.2 µs, baseline 1,901.7 µs, noise 13.1%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/10000",
            "value": 27.86,
            "unit": "% of baseline",
            "extra": "head 5,116.9 µs, baseline 18,367.0 µs, noise 14.2%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/100000",
            "value": 27.88,
            "unit": "% of baseline",
            "extra": "head 50,752.2 µs, baseline 182,046.3 µs, noise 15.5%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 84.07,
            "unit": "% of baseline",
            "extra": "head 13.8 µs, baseline 16.4 µs, noise 14.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 88.1,
            "unit": "% of baseline",
            "extra": "head 199.1 µs, baseline 226.0 µs, noise 12.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 80.92,
            "unit": "% of baseline",
            "extra": "head 1,745.8 µs, baseline 2,157.4 µs, noise 18.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 78.99,
            "unit": "% of baseline",
            "extra": "head 578.3 µs, baseline 732.1 µs, noise 20.7%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 79.56,
            "unit": "% of baseline",
            "extra": "head 4,547.8 µs, baseline 5,716.2 µs, noise 23.2%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 78.38,
            "unit": "% of baseline",
            "extra": "head 37,999.6 µs, baseline 48,480.2 µs, noise 24.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 67.97,
            "unit": "% of baseline",
            "extra": "head 0.6 µs, baseline 0.9 µs, noise 15.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 66.98,
            "unit": "% of baseline",
            "extra": "head 4.1 µs, baseline 6.1 µs, noise 23.5%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 65.48,
            "unit": "% of baseline",
            "extra": "head 39.4 µs, baseline 60.2 µs, noise 23.2%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          }
        ]
      },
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
          "id": "536300ac7196fc71c6500670a2963c4d93360f33",
          "message": "Merge branch 'main' of https://github.com/thomasmatecki/rump",
          "timestamp": "2026-11-30T02:24:22Z",
          "tree_id": "9f8cc95e038c6791ec35ed7c4da2847a5c485434",
          "url": "https://github.com/thomasmatecki/rump/commit/536300ac7196fc71c6500670a2963c4d93360f33"
        },
        "date": 1796006299418,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 22.25,
            "unit": "% of baseline",
            "extra": "head 1,004.7 µs, baseline 4,516.3 µs, noise 17.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/10000",
            "value": 18.6,
            "unit": "% of baseline",
            "extra": "head 8,790.1 µs, baseline 47,263.9 µs, noise 12.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/100000",
            "value": 19.65,
            "unit": "% of baseline",
            "extra": "head 90,974.9 µs, baseline 463,058.9 µs, noise 7.2%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 93.13,
            "unit": "% of baseline",
            "extra": "head 34.8 µs, baseline 37.3 µs, noise 7.1%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 75.35,
            "unit": "% of baseline",
            "extra": "head 347.2 µs, baseline 460.7 µs, noise 1.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 76.78,
            "unit": "% of baseline",
            "extra": "head 3,394.3 µs, baseline 4,420.6 µs, noise 14.7%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 94.44,
            "unit": "% of baseline",
            "extra": "head 1,148.8 µs, baseline 1,216.5 µs, noise 11.1%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 81.41,
            "unit": "% of baseline",
            "extra": "head 7,966.3 µs, baseline 9,784.8 µs, noise 7.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 82.81,
            "unit": "% of baseline",
            "extra": "head 71,136.6 µs, baseline 85,900.1 µs, noise 5.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 96.74,
            "unit": "% of baseline",
            "extra": "head 2.2 µs, baseline 2.3 µs, noise 0.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 62.05,
            "unit": "% of baseline",
            "extra": "head 9.1 µs, baseline 14.7 µs, noise 1.9%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 50.98,
            "unit": "% of baseline",
            "extra": "head 88.5 µs, baseline 173.6 µs, noise 25.7%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "95b5e76292b77e1a0f92ceb04e3002ceb51686be",
          "message": "Fix profiles (#108)",
          "timestamp": "2026-11-29T21:25:18-05:00",
          "tree_id": "a7e56d098c5c6b7fa0111c4ee5cc3fcfa97f3c95",
          "url": "https://github.com/thomasmatecki/rump/commit/95b5e76292b77e1a0f92ceb04e3002ceb51686be"
        },
        "date": 1796006429952,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 27.08,
            "unit": "% of baseline",
            "extra": "head 1,184.3 µs, baseline 4,374.0 µs, noise 42.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/10000",
            "value": 27.79,
            "unit": "% of baseline",
            "extra": "head 10,228.2 µs, baseline 36,804.5 µs, noise 18.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/100000",
            "value": 24.29,
            "unit": "% of baseline",
            "extra": "head 101,438.0 µs, baseline 417,540.8 µs, noise 2.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 67.67,
            "unit": "% of baseline",
            "extra": "head 25.8 µs, baseline 38.2 µs, noise 12.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 63.44,
            "unit": "% of baseline",
            "extra": "head 347.5 µs, baseline 547.7 µs, noise 30.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 93.66,
            "unit": "% of baseline",
            "extra": "head 3,743.6 µs, baseline 3,997.0 µs, noise 20.9%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 71.3,
            "unit": "% of baseline",
            "extra": "head 969.9 µs, baseline 1,360.4 µs, noise 18.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 73.66,
            "unit": "% of baseline",
            "extra": "head 7,228.3 µs, baseline 9,813.0 µs, noise 0.9%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 84.85,
            "unit": "% of baseline",
            "extra": "head 67,452.0 µs, baseline 79,497.0 µs, noise 10.1%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 63.44,
            "unit": "% of baseline",
            "extra": "head 1.3 µs, baseline 2.1 µs, noise 8.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 63.16,
            "unit": "% of baseline",
            "extra": "head 8.4 µs, baseline 13.4 µs, noise 1.7%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 74.03,
            "unit": "% of baseline",
            "extra": "head 104.2 µs, baseline 140.8 µs, noise 28.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "75ca4e04fd35af92005e2aa31de9dc61e9208b19",
          "message": "[ergonomics] Match keywords in any case (#111)\n\nKeywords were uppercase only, so `insert a = 1 and b = 2 matching {id=1}`\ndidn't parse: `insert` and `and` lexed as names. The lexer now compares\nwords to the keyword tables with `eq_ignore_ascii_case`, as SQL does, so\nevery case of a keyword is the keyword and is reserved. A dotted name is\nstill one word (`user.in` is a field), and only whole words match\n(`MATCHES` stays a name). Errors show keywords in uppercase.\n\nFixes #110\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs",
          "timestamp": "2026-11-29T21:26:10-05:00",
          "tree_id": "446c3b069597b0cae9457c3974a2949e222a9e02",
          "url": "https://github.com/thomasmatecki/rump/commit/75ca4e04fd35af92005e2aa31de9dc61e9208b19"
        },
        "date": 1796006488118,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 28.73,
            "unit": "% of baseline",
            "extra": "head 1,218.2 µs, baseline 4,240.9 µs, noise 6.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/10000",
            "value": 23.24,
            "unit": "% of baseline",
            "extra": "head 9,996.3 µs, baseline 43,009.1 µs, noise 0.4%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/100000",
            "value": 23.19,
            "unit": "% of baseline",
            "extra": "head 98,440.0 µs, baseline 424,454.4 µs, noise 0.9%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 94.56,
            "unit": "% of baseline",
            "extra": "head 28.9 µs, baseline 30.6 µs, noise 37.5%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 99.69,
            "unit": "% of baseline",
            "extra": "head 406.0 µs, baseline 407.2 µs, noise 6.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 78.3,
            "unit": "% of baseline",
            "extra": "head 3,317.3 µs, baseline 4,236.7 µs, noise 16.1%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 61.98,
            "unit": "% of baseline",
            "extra": "head 913.1 µs, baseline 1,473.2 µs, noise 29.9%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 104.95,
            "unit": "% of baseline",
            "extra": "head 9,744.5 µs, baseline 9,285.3 µs, noise 10.1%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 88.19,
            "unit": "% of baseline",
            "extra": "head 65,903.9 µs, baseline 74,727.3 µs, noise 23.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 64.77,
            "unit": "% of baseline",
            "extra": "head 1.5 µs, baseline 2.3 µs, noise 39.2%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 78.42,
            "unit": "% of baseline",
            "extra": "head 9.8 µs, baseline 12.4 µs, noise 7.5%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 64.36,
            "unit": "% of baseline",
            "extra": "head 88.0 µs, baseline 136.8 µs, noise 4.9%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8c50ff6fabf51acafe8f61ad2b00957573bc44f3",
          "message": "Add fixed-point decimal values, with ranges (#109)\n\n* Add fixed-point decimal values, with ranges\n\nA decimal is an i64 of millionths, one scale for every field: `12.5`,\n`price < 9.99`, `lat BETWEEN 40.70 AND 40.80`. Binding a term or a MATCH\nvalue to a decimal field turns it into its millionths as integers, so\nnormalizing, posting and matching are unchanged.\n\nAn integer comparison keeps whether each end was strict until the\nfield's type is known, so `price > 9` matches 9.5 on a decimal field. A\ndecimal bound with more than 6 places rounds the way that keeps its\nmeaning; in a set or a document it's an error. An integer on a decimal\nfield is a decimal; a decimal on an integer field is a type mismatch.\n\nThe wire format gains decimal values, how each range was written,\nFieldType.Decimal and Reason.OutOfRange, all added at the ends.\n\nFixes #105\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs\n\n* Give each decimal field its own scale, from its first INSERT\n\nA decimal was a fixed 6 places, counted in millionths. Now a decimal\nis exactly what was written, its digits and places (up to 18 of each),\nand each decimal field has a scale: the most places written for it in\nthe INSERT that adds it, trailing zeros included, so `price = 12.50`\nmakes decimal(2). The index still stores plain i64s, now in units of\nthe field's scale, so `12.5` on decimal(2) is 1250. DESCRIBE shows the\nscale.\n\nBinding does all the rounding, against the field's scale: a value with\na nonzero digit past it is an error (ExecuteError::TooPrecise,\nReason::TooPrecise), and a comparison's bound rounds inward. So\ndecimal ranges stay as written until bound (Scale::Decimal), and the\nwire sends decimals and range bounds as digits and places, folded into\nstruct vectors so the verifier checks no more fields per term than\nbefore. Documents print decimals as written.\n\nRanges at small scales post far fewer blocks: build_range_index at\nscale 2 is 198M instructions against 508M at scale 6.\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs\n\n* [readability] Rename IndexValue's Integer variant to I64\n\nIt holds whatever i64 the index files a value under: an integer, a\nboolean as 0 or 1, a decimal in units of its field's scale, or a range\nblock's prefix. `Integer` read as \"the user wrote an integer\", like\nValueRef::Integer; `I64` says what the index does with it, compare and\nhash an i64, and the doc comment lists what it stands for.\n\nClaude-Session: https://claude.ai/code/session_01QjKixVPbm8DndGNCbn5yQs",
          "timestamp": "2026-11-29T23:00:32-05:00",
          "tree_id": "16650ee6c0ee3d46c2dfadb6ca07c5313a0322d8",
          "url": "https://github.com/thomasmatecki/rump/commit/8c50ff6fabf51acafe8f61ad2b00957573bc44f3"
        },
        "date": 1796011873304,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 33.81,
            "unit": "% of baseline",
            "extra": "head 597.5 µs, baseline 1,767.1 µs, noise 0.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/10000",
            "value": 28.85,
            "unit": "% of baseline",
            "extra": "head 5,048.4 µs, baseline 17,499.2 µs, noise 7.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "insert/100000",
            "value": 28.76,
            "unit": "% of baseline",
            "extra": "head 50,047.4 µs, baseline 173,999.2 µs, noise 6.0%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 73.34,
            "unit": "% of baseline",
            "extra": "head 11.9 µs, baseline 16.3 µs, noise 9.0%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 80.12,
            "unit": "% of baseline",
            "extra": "head 170.9 µs, baseline 213.3 µs, noise 3.8%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 81.82,
            "unit": "% of baseline",
            "extra": "head 1,644.9 µs, baseline 2,010.4 µs, noise 8.3%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 78.03,
            "unit": "% of baseline",
            "extra": "head 516.7 µs, baseline 662.2 µs, noise 4.1%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 72.84,
            "unit": "% of baseline",
            "extra": "head 4,012.8 µs, baseline 5,508.8 µs, noise 19.5%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 84.14,
            "unit": "% of baseline",
            "extra": "head 35,162.6 µs, baseline 41,789.6 µs, noise 1.7%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 54.04,
            "unit": "% of baseline",
            "extra": "head 0.5 µs, baseline 0.9 µs, noise 19.7%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 61.39,
            "unit": "% of baseline",
            "extra": "head 3.3 µs, baseline 5.4 µs, noise 2.1%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 66.92,
            "unit": "% of baseline",
            "extra": "head 34.9 µs, baseline 52.1 µs, noise 4.6%, Intel(R) Core(TM) i7-7700T CPU @ 2.90GHz"
          }
        ]
      },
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
          "id": "ebd576d1abb6ed10903af9af22bd4e48028b9566",
          "message": "switch to openrtb.py",
          "timestamp": "2026-12-01T01:36:25Z",
          "tree_id": "dbc2f2334b27a35eaa2d3cfc20e3e4d2af46dd15",
          "url": "https://github.com/thomasmatecki/rump/commit/ebd576d1abb6ed10903af9af22bd4e48028b9566"
        },
        "date": 1796089673260,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 37.16,
            "unit": "% of baseline",
            "extra": "head 423.5 µs, baseline 1,139.8 µs, noise 0.2%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 32.29,
            "unit": "% of baseline",
            "extra": "head 3,536.1 µs, baseline 10,952.4 µs, noise 1.8%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 31.39,
            "unit": "% of baseline",
            "extra": "head 35,495.0 µs, baseline 113,076.0 µs, noise 0.6%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 76.96,
            "unit": "% of baseline",
            "extra": "head 7.4 µs, baseline 9.6 µs, noise 0.2%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 83.24,
            "unit": "% of baseline",
            "extra": "head 64.0 µs, baseline 76.8 µs, noise 0.1%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 89.52,
            "unit": "% of baseline",
            "extra": "head 1,214.0 µs, baseline 1,356.1 µs, noise 0.4%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 41.39,
            "unit": "% of baseline",
            "extra": "head 147.4 µs, baseline 356.2 µs, noise 11.1%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 86.66,
            "unit": "% of baseline",
            "extra": "head 2,882.0 µs, baseline 3,325.5 µs, noise 0.0%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 84.83,
            "unit": "% of baseline",
            "extra": "head 24,986.3 µs, baseline 29,454.0 µs, noise 0.1%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 55.57,
            "unit": "% of baseline",
            "extra": "head 0.3 µs, baseline 0.6 µs, noise 2.0%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 63.56,
            "unit": "% of baseline",
            "extra": "head 2.1 µs, baseline 3.4 µs, noise 4.0%, AMD EPYC 9V74 80-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 65.68,
            "unit": "% of baseline",
            "extra": "head 21.9 µs, baseline 33.4 µs, noise 0.8%, AMD EPYC 9V74 80-Core Processor"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "thomas.matecki@gmail.com",
            "name": "Thomas Matecki",
            "username": "thomasmatecki"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d776080876e4924817d59b2797e1beee7cea44e3",
          "message": "Update RUMP description in README\n\nClarify the description of RUMP to include its use as a datastore.",
          "timestamp": "2026-12-02T23:02:36-05:00",
          "tree_id": "cc62765aa4c396d6450076ff2d343cf642e9471f",
          "url": "https://github.com/thomasmatecki/rump/commit/d776080876e4924817d59b2797e1beee7cea44e3"
        },
        "date": 1796271060581,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "insert/1000",
            "value": 35.75,
            "unit": "% of baseline",
            "extra": "head 509.9 µs, baseline 1,426.2 µs, noise 0.1%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/10000",
            "value": 31.3,
            "unit": "% of baseline",
            "extra": "head 4,287.3 µs, baseline 13,698.8 µs, noise 0.6%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "insert/100000",
            "value": 29.28,
            "unit": "% of baseline",
            "extra": "head 41,246.0 µs, baseline 140,844.1 µs, noise 0.6%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 75.16,
            "unit": "% of baseline",
            "extra": "head 8.6 µs, baseline 11.4 µs, noise 1.7%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 88.8,
            "unit": "% of baseline",
            "extra": "head 132.8 µs, baseline 149.6 µs, noise 0.9%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 90.77,
            "unit": "% of baseline",
            "extra": "head 1,403.6 µs, baseline 1,546.3 µs, noise 0.2%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/1000",
            "value": 77.49,
            "unit": "% of baseline",
            "extra": "head 356.8 µs, baseline 460.4 µs, noise 0.3%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 85.29,
            "unit": "% of baseline",
            "extra": "head 3,311.3 µs, baseline 3,882.3 µs, noise 0.2%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 85.01,
            "unit": "% of baseline",
            "extra": "head 29,081.2 µs, baseline 34,209.5 µs, noise 0.1%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 55.22,
            "unit": "% of baseline",
            "extra": "head 0.4 µs, baseline 0.7 µs, noise 0.3%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 63.94,
            "unit": "% of baseline",
            "extra": "head 2.7 µs, baseline 4.2 µs, noise 0.1%, AMD EPYC 7763 64-Core Processor"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 67.59,
            "unit": "% of baseline",
            "extra": "head 28.1 µs, baseline 41.6 µs, noise 0.2%, AMD EPYC 7763 64-Core Processor"
          }
        ]
      }
    ]
  }
}