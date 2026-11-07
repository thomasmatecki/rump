window.BENCHMARK_DATA = {
  "lastUpdate": 1794024971720,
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
          "id": "d4b99b517d13408f326152a279fd99c8d4867ef0",
          "message": "Bump wiki: #22 closed, #23 opened\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS",
          "timestamp": "2026-11-05T11:43:31Z",
          "tree_id": "ba3cc00a8217eebfbdc1b01e78d0be71663dc7a1",
          "url": "https://github.com/thomasmatecki/rump/commit/d4b99b517d13408f326152a279fd99c8d4867ef0"
        },
        "date": 1793879697886,
        "tool": "cargo",
        "benches": [
          {
            "name": "match_iter/mixed/1000",
            "value": 673409,
            "range": "± 42467",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 14591,
            "range": "± 236",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 834,
            "range": "± 81",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 4672356,
            "range": "± 72247",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 173407,
            "range": "± 1062",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 4947,
            "range": "± 428",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 42294033,
            "range": "± 202796",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 1826885,
            "range": "± 24604",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 46944,
            "range": "± 190",
            "unit": "ns/iter"
          },
          {
            "name": "insert/1000",
            "value": 1632579,
            "range": "± 43850",
            "unit": "ns/iter"
          },
          {
            "name": "insert/10000",
            "value": 15320874,
            "range": "± 262511",
            "unit": "ns/iter"
          },
          {
            "name": "insert/100000",
            "value": 174487980,
            "range": "± 7883783",
            "unit": "ns/iter"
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
          "id": "05678e7f77ae003c0c155dbe0e532413e1a64e8e",
          "message": "Add a manual workflow comparing two commits' benchmarks on one runner\n\nThe per-push Benchmarks job lands on a different shared runner each\ntime: insert, which #22 didn't touch, moved 14-25% between two runs.\nRunning base, head and base again in one job measures the change\nagainst the same machine and shows that machine's noise.\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS",
          "timestamp": "2026-11-05T12:09:01Z",
          "tree_id": "1953de46acbd9d3e03228971a82b77858b8d434f",
          "url": "https://github.com/thomasmatecki/rump/commit/05678e7f77ae003c0c155dbe0e532413e1a64e8e"
        },
        "date": 1793881053721,
        "tool": "cargo",
        "benches": [
          {
            "name": "match_iter/mixed/1000",
            "value": 698251,
            "range": "± 11155",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 14699,
            "range": "± 332",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 751,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 4927783,
            "range": "± 301738",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 178083,
            "range": "± 2961",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 4356,
            "range": "± 53",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 44676662,
            "range": "± 1678665",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 1956833,
            "range": "± 84088",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 42244,
            "range": "± 629",
            "unit": "ns/iter"
          },
          {
            "name": "insert/1000",
            "value": 1470695,
            "range": "± 29367",
            "unit": "ns/iter"
          },
          {
            "name": "insert/10000",
            "value": 13651582,
            "range": "± 284371",
            "unit": "ns/iter"
          },
          {
            "name": "insert/100000",
            "value": 166996155,
            "range": "± 8369313",
            "unit": "ns/iter"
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
          "id": "7ff42e1565429976596d981118d63168d7fd8e7b",
          "message": "Bump wiki: #10 closed\n\nClaude-Session: https://claude.ai/code/session_01QjKixXEA3SgXq9zbDYr6KS",
          "timestamp": "2026-11-05T13:49:08Z",
          "tree_id": "5f65e5c9155a49f2dfb7d1c8fe426ac9bef14af7",
          "url": "https://github.com/thomasmatecki/rump/commit/7ff42e1565429976596d981118d63168d7fd8e7b"
        },
        "date": 1793889663771,
        "tool": "cargo",
        "benches": [
          {
            "name": "match_iter/mixed/1000",
            "value": 350435,
            "range": "± 28227",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 7144,
            "range": "± 109",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 425,
            "range": "± 28",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 3249868,
            "range": "± 205626",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 61877,
            "range": "± 6273",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 2781,
            "range": "± 294",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 28756272,
            "range": "± 386675",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 1254365,
            "range": "± 21259",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 27772,
            "range": "± 281",
            "unit": "ns/iter"
          },
          {
            "name": "insert/1000",
            "value": 1008056,
            "range": "± 62364",
            "unit": "ns/iter"
          },
          {
            "name": "insert/10000",
            "value": 8942754,
            "range": "± 633460",
            "unit": "ns/iter"
          },
          {
            "name": "insert/100000",
            "value": 97478031,
            "range": "± 7073195",
            "unit": "ns/iter"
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
          "id": "44226c62f94f26578787fab2ed469f6b81fa546d",
          "message": "Update docs",
          "timestamp": "2026-11-05T16:17:27Z",
          "tree_id": "abc428eb2b20e08133901dd0679021fa3731f337",
          "url": "https://github.com/thomasmatecki/rump/commit/44226c62f94f26578787fab2ed469f6b81fa546d"
        },
        "date": 1793895803462,
        "tool": "cargo",
        "benches": [
          {
            "name": "match_iter/mixed/1000",
            "value": 467717,
            "range": "± 50476",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/hot/1000",
            "value": 11578,
            "range": "± 309",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/skewed/1000",
            "value": 709,
            "range": "± 27",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/mixed/10000",
            "value": 3895086,
            "range": "± 31921",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/hot/10000",
            "value": 150999,
            "range": "± 1067",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/skewed/10000",
            "value": 4195,
            "range": "± 511",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/mixed/100000",
            "value": 34498191,
            "range": "± 167278",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/hot/100000",
            "value": 1579025,
            "range": "± 45387",
            "unit": "ns/iter"
          },
          {
            "name": "match_iter/skewed/100000",
            "value": 41743,
            "range": "± 588",
            "unit": "ns/iter"
          },
          {
            "name": "insert/1000",
            "value": 1522385,
            "range": "± 188034",
            "unit": "ns/iter"
          },
          {
            "name": "insert/10000",
            "value": 14684378,
            "range": "± 245345",
            "unit": "ns/iter"
          },
          {
            "name": "insert/100000",
            "value": 150912048,
            "range": "± 2487604",
            "unit": "ns/iter"
          },
          {
            "name": "engine/match/10000",
            "value": 6633438,
            "range": "± 40179",
            "unit": "ns/iter"
          },
          {
            "name": "engine/insert/1000",
            "value": 6876718,
            "range": "± 43666",
            "unit": "ns/iter"
          }
        ]
      }
    ],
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
      }
    ]
  }
}