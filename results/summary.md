### Construction, insertion and memory (median of 5, 1 thread)

| topology | txs | vtxos | rounds | edges | shared index | bfs store | grb store | bfs insert/tx | grb insert/tx | grb settle | bfs origin check+insert | grb origin check+insert | bfs store bytes | grb store bytes | index bytes |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| chain | 1,000 | 1,000 | 1 | 999 | 1.32 ms | 346 µs | 30.9 µs | 1.9 µs | 1.15 µs | 58.4 µs | 13.5 µs | 4.37 ms | 80 KB | 18.5 KB | 116 KB |
| chain | 10,000 | 10,000 | 1 | 9,999 | 9.98 ms | 426 µs | 229 µs | 1.15 µs | 1.12 µs | 438 µs | 89.9 µs | 41.7 ms | 800 KB | 180 KB | 1.26 MB |
| chain | 100,000 | 100,000 | 1 | 99,999 | 101 ms | 3.11 ms | 4.73 ms | 1.14 µs | 1.13 µs | 4.41 ms | 1.24 ms | 473 ms | 8 MB | 1.8 MB | 10.1 MB |
| chain | 1,000,000 | 1,000,000 | 1 | 999,999 | 1.02 s | 56.5 ms | 32.2 ms | 2.65 µs | 1.96 µs | 50.5 ms | 13.2 ms | 4.39 s | 80 MB | 18 MB | 118 MB |
| tree4 | 1,000 | 3,997 | 1 | 3,996 | 1.4 ms | 88.7 µs | 11.7 µs | 1.7 µs | 2.72 µs | 132 µs | 2.07 µs | 156 µs | 272 KB | 72.4 KB | 462 KB |
| tree4 | 10,000 | 39,997 | 1 | 39,996 | 13.6 ms | 1.3 ms | 1.43 ms | 1.75 µs | 1.86 µs | 1.11 ms | 2.31 µs | 928 µs | 2.72 MB | 720 KB | 5.04 MB |
| tree4 | 100,000 | 399,997 | 1 | 399,996 | 136 ms | 13.2 ms | 14.9 ms | 1.98 µs | 2.01 µs | 10.9 ms | 9.4 µs | 9.35 ms | 27.2 MB | 7.2 MB | 40.3 MB |
| tree4 | 1,000,000 | 3,999,997 | 1 | 3,999,996 | 1.65 s | 208 ms | 43.4 ms | 1.81 µs | 4.08 µs | 135 ms | 12.3 µs | 91.4 ms | 272 MB | 72 MB | 473 MB |
| diamond8 | 1,000 | 1,700 | 1 | 2,392 | 1.2 ms | 89.8 µs | 48.9 µs | 1.29 µs | 1.53 µs | 83.6 µs | 18 µs | 1.23 ms | 139 KB | 38 KB | 158 KB |
| diamond8 | 10,000 | 17,000 | 1 | 23,992 | 12.2 ms | 660 µs | 1.06 ms | 1.49 µs | 1.61 µs | 768 µs | 149 µs | 12.5 ms | 1.39 MB | 376 KB | 2.52 MB |
| diamond8 | 100,000 | 170,000 | 1 | 239,992 | 125 ms | 11.2 ms | 786 µs | 1.5 µs | 1.59 µs | 7.8 ms | 2.82 ms | 147 ms | 13.9 MB | 3.76 MB | 20.2 MB |
| diamond8 | 1,000,000 | 1,700,000 | 1 | 2,399,992 | 1.36 s | 91.9 ms | 96.8 ms | 1.62 µs | 2.93 µs | 81 ms | 50.9 ms | 1.54 s | 139 MB | 37.6 MB | 161 MB |
| mixed | 1,000 | 2,057 | 9 | 2,505 | 1.25 ms | 112 µs | 304 µs | 1.59 µs | 1.74 µs | 131 µs | 4.15 µs | 118 µs | 149 KB | 42 KB | 315 KB |
| mixed | 10,000 | 22,062 | 100 | 25,248 | 11.9 ms | 899 µs | 1.89 ms | 1.48 µs | 1.53 µs | 1.2 ms | 3.38 µs | 516 µs | 1.57 MB | 429 KB | 2.52 MB |
| mixed | 100,000 | 219,371 | 950 | 253,257 | 121 ms | 9.1 ms | 29.5 ms | 1.51 µs | 1.58 µs | 12.2 ms | 5.8 µs | 5.08 ms | 15.6 MB | 4.29 MB | 20.2 MB |
| mixed | 1,000,000 | 2,219,865 | 9,928 | 2,531,586 | 1.35 s | 111 ms | 280 ms | 1.41 µs | 4.21 µs | 138 ms | 9.45 µs | 53.5 ms | 157 MB | 43.1 MB | 323 MB |
| mixed-cp | 1,000 | 1,334 | 3 | 1,485 | 1.05 ms | 55.1 µs | 130 µs | 1.19 µs | 1.22 µs | 76.5 µs | 3.62 µs | 193 µs | 103 KB | 26 KB | 158 KB |
| mixed-cp | 10,000 | 14,504 | 37 | 15,921 | 11 ms | 733 µs | 1.01 ms | 1.78 µs | 1.82 µs | 772 µs | 3 µs | 352 µs | 1.09 MB | 276 KB | 1.85 MB |
| mixed-cp | 100,000 | 146,419 | 376 | 158,814 | 111 ms | 7.48 ms | 12.5 ms | 1.34 µs | 1.32 µs | 7.21 ms | 4.16 µs | 3.26 ms | 10.9 MB | 2.76 MB | 20.2 MB |
| mixed-cp | 1,000,000 | 1,474,915 | 3,887 | 1,591,520 | 1.11 s | 305 ms | 132 ms | 1.4 µs | 2.64 µs | 74.8 ms | 5.13 µs | 33 ms | 110 MB | 27.7 MB | 161 MB |
| merge20 | 1,000 | 3,012 | 9 | 4,756 | 1.45 ms | 158 µs | 504 µs | 2.03 µs | 2.23 µs | 187 µs | 2.74 µs | 78.5 µs | 229 KB | 72.1 KB | 315 KB |
| merge20 | 10,000 | 32,316 | 99 | 47,853 | 15.6 ms | 831 µs | 4.93 ms | 1.65 µs | 1.91 µs | 1.79 ms | 3.79 µs | 671 µs | 2.39 MB | 738 KB | 3.7 MB |
| merge20 | 100,000 | 331,466 | 1,042 | 475,177 | 157 ms | 7.53 ms | 52.7 ms | 2.04 µs | 2.19 µs | 18.7 ms | 9.28 µs | 6.76 ms | 24.3 MB | 7.4 MB | 40.4 MB |
| merge20 | 1,000,000 | 3,274,303 | 10,097 | 4,746,740 | 1.64 s | 186 ms | 562 ms | 1.84 µs | 5.25 µs | 204 ms | 10.5 µs | 81.2 ms | 241 MB | 73.7 MB | 323 MB |

`store` = build time minus the shared VTXO index (txid hashing, mapping, validation), which both engines pay.
`settle` = assembling GraphBLAS pending tuples after inserting `insert_m` transactions.

### Query latency (Criterion, median per-iteration time)

**ancestors_deep**

| topology | n | bfs | grb t1 | grb/bfs t1 |
|---|---|---|---|---|
| chain | 1,000,000 | 20.1 ms | 4.39 s | 2.2e+02× |
| chain | 100,000 | 1.08 ms | 410 ms | 3.8e+02× |
| chain | 10,000 | 82.6 µs | 40.2 ms | 4.9e+02× |
| chain | 1,000 | 7.76 µs | 3.8 ms | 4.9e+02× |
| diamond8 | 1,000,000 | 33.1 ms | 1.35 s | 41× |
| diamond8 | 100,000 | 3.32 ms | 126 ms | 38× |
| diamond8 | 10,000 | 161 µs | 12.3 ms | 76× |
| diamond8 | 1,000 | 16.2 µs | 1.22 ms | 75× |
| merge20 | 1,000,000 | 7.19 µs | 29.9 µs | 4.2× |
| merge20 | 100,000 | 679 ns | 13.3 µs | 20× |
| merge20 | 10,000 | 175 ns | 13.7 µs | 78× |
| merge20 | 1,000 | 139 ns | 12.7 µs | 92× |
| mixed | 1,000,000 | 5.08 µs | 110 µs | 22× |
| mixed | 100,000 | 948 ns | 70.7 µs | 75× |
| mixed | 10,000 | 178 ns | 13.5 µs | 76× |
| mixed | 1,000 | 981 ns | 85.6 µs | 87× |
| mixed-cp | 1,000,000 | 3.41 µs | 46.7 µs | 14× |
| mixed-cp | 100,000 | 359 ns | 14 µs | 39× |
| mixed-cp | 10,000 | 155 ns | 13.5 µs | 87× |
| mixed-cp | 1,000 | 1.12 µs | 146 µs | 1.3e+02× |
| tree4 | 1,000,000 | 9.59 µs | 93.8 µs | 9.8× |
| tree4 | 100,000 | 1.18 µs | 85.1 µs | 72× |
| tree4 | 10,000 | 293 ns | 68.6 µs | 2.3e+02× |
| tree4 | 1,000 | 198 ns | 53.3 µs | 2.7e+02× |

**ancestors_mid**

| topology | n | bfs | grb t1 | grb/bfs t1 |
|---|---|---|---|---|
| chain | 1,000,000 | 6.23 ms | 2.34 s | 3.8e+02× |
| chain | 100,000 | 421 µs | 221 ms | 5.3e+02× |
| chain | 10,000 | 41.3 µs | 22 ms | 5.3e+02× |
| chain | 1,000 | 4.12 µs | 2.05 ms | 5e+02× |
| diamond8 | 1,000,000 | 19.3 ms | 779 ms | 40× |
| diamond8 | 100,000 | 1.25 ms | 68.4 ms | 55× |
| diamond8 | 10,000 | 81 µs | 6.55 ms | 81× |
| diamond8 | 1,000 | 8.05 µs | 639 µs | 79× |
| merge20 | 1,000,000 | 8.16 µs | 86.7 µs | 11× |
| merge20 | 100,000 | 1.5 µs | 81.8 µs | 55× |
| merge20 | 10,000 | 204 ns | 37.2 µs | 1.8e+02× |
| merge20 | 1,000 | 112 ns | 22.6 µs | 2e+02× |
| mixed | 1,000,000 | 4.82 µs | 54 µs | 11× |
| mixed | 100,000 | 498 ns | 29.4 µs | 59× |
| mixed | 10,000 | 176 ns | 21.3 µs | 1.2e+02× |
| mixed | 1,000 | 347 ns | 31.1 µs | 89× |
| mixed-cp | 1,000,000 | 3.28 µs | 24.7 µs | 7.5× |
| mixed-cp | 100,000 | 467 ns | 61.3 µs | 1.3e+02× |
| mixed-cp | 10,000 | 172 ns | 37.3 µs | 2.2e+02× |
| mixed-cp | 1,000 | 205 ns | 29.8 µs | 1.5e+02× |
| tree4 | 1,000,000 | 9.42 µs | 93.8 µs | 10× |
| tree4 | 100,000 | 1.05 µs | 77.3 µs | 74× |
| tree4 | 10,000 | 283 ns | 60.6 µs | 2.1e+02× |
| tree4 | 1,000 | 205 ns | 53.2 µs | 2.6e+02× |

**common**

| topology | n | bfs | grb t1 | grb/bfs t1 |
|---|---|---|---|---|
| chain | 1,000,000 | 30.1 ms | 8.84 s | 2.9e+02× |
| chain | 100,000 | 1.93 ms | 818 ms | 4.2e+02× |
| chain | 10,000 | 156 µs | 79.2 ms | 5.1e+02× |
| chain | 1,000 | 15.9 µs | 8.13 ms | 5.1e+02× |
| diamond8 | 1,000,000 | 75.5 ms | 2.68 s | 36× |
| diamond8 | 100,000 | 4.79 ms | 255 ms | 53× |
| diamond8 | 10,000 | 302 µs | 27.6 ms | 91× |
| diamond8 | 1,000 | 30.6 µs | 2.41 ms | 79× |
| merge20 | 1,000,000 | 33.4 µs | 53.7 µs | 1.6× |
| merge20 | 100,000 | 2.8 µs | 37.1 µs | 13× |
| merge20 | 10,000 | 440 ns | 27.6 µs | 63× |
| merge20 | 1,000 | 178 ns | 52.9 µs | 3e+02× |
| mixed | 1,000,000 | 25.4 µs | 278 µs | 11× |
| mixed | 100,000 | 2.83 µs | 144 µs | 51× |
| mixed | 10,000 | 395 ns | 27.8 µs | 70× |
| mixed | 1,000 | 3.42 µs | 189 µs | 55× |
| mixed-cp | 1,000,000 | 16.1 µs | 75.7 µs | 4.7× |
| mixed-cp | 100,000 | 1.22 µs | 45.3 µs | 37× |
| mixed-cp | 10,000 | 345 ns | 27.3 µs | 79× |
| mixed-cp | 1,000 | 2.39 µs | 337 µs | 1.4e+02× |
| tree4 | 1,000,000 | 47.3 µs | 191 µs | 4× |
| tree4 | 100,000 | 3.78 µs | 171 µs | 45× |
| tree4 | 10,000 | 814 ns | 141 µs | 1.7e+02× |
| tree4 | 1,000 | 447 ns | 106 µs | 2.4e+02× |

**descendants_mid**

| topology | n | bfs | grb t1 | grb/bfs t1 |
|---|---|---|---|---|
| chain | 1,000,000 | 5.58 ms | 2.33 s | 4.2e+02× |
| chain | 100,000 | 395 µs | 222 ms | 5.6e+02× |
| chain | 10,000 | 38.4 µs | 21.4 ms | 5.6e+02× |
| chain | 1,000 | 4.2 µs | 2.04 ms | 4.9e+02× |
| diamond8 | 1,000,000 | 10.4 ms | 764 ms | 74× |
| diamond8 | 100,000 | 858 µs | 69.7 ms | 81× |
| diamond8 | 10,000 | 72.9 µs | 6.48 ms | 89× |
| diamond8 | 1,000 | 7.51 µs | 626 µs | 83× |
| merge20 | 1,000,000 | 6.8 µs | 70.9 µs | 10× |
| merge20 | 100,000 | 1.32 µs | 42.8 µs | 33× |
| merge20 | 10,000 | 598 ns | 62.8 µs | 1e+02× |
| merge20 | 1,000 | 1.67 µs | 107 µs | 64× |
| mixed | 1,000,000 | 4.76 µs | 53.5 µs | 11× |
| mixed | 100,000 | 1.99 µs | 131 µs | 66× |
| mixed | 10,000 | 182 ns | 22.1 µs | 1.2e+02× |
| mixed | 1,000 | 456 ns | 62.6 µs | 1.4e+02× |
| mixed-cp | 1,000,000 | 3.19 µs | 22.4 µs | 7× |
| mixed-cp | 100,000 | 466 ns | 61.5 µs | 1.3e+02× |
| mixed-cp | 10,000 | 327 ns | 68.7 µs | 2.1e+02× |
| mixed-cp | 1,000 | 878 ns | 154 µs | 1.8e+02× |
| tree4 | 1,000,000 | 9.43 µs | 4.22 µs | 0.45× |
| tree4 | 100,000 | 744 ns | 4.22 µs | 5.7× |
| tree4 | 10,000 | 150 ns | 4.07 µs | 27× |
| tree4 | 1,000 | 75 ns | 4 µs | 53× |

**descendants_root**

| topology | n | bfs | grb t1 | grb/bfs t1 |
|---|---|---|---|---|
| chain | 1,000,000 | 19.2 ms | 4.26 s | 2.2e+02× |
| chain | 100,000 | 1 ms | 410 ms | 4.1e+02× |
| chain | 10,000 | 77.1 µs | 40.6 ms | 5.3e+02× |
| chain | 1,000 | 7.88 µs | 3.81 ms | 4.8e+02× |
| diamond8 | 1,000,000 | 27.2 ms | 1.36 s | 50× |
| diamond8 | 100,000 | 2.35 ms | 126 ms | 54× |
| diamond8 | 10,000 | 151 µs | 12.3 ms | 81× |
| diamond8 | 1,000 | 15.3 µs | 1.2 ms | 79× |
| merge20 | 1,000,000 | 8.55 µs | 271 µs | 32× |
| merge20 | 100,000 | 2.56 µs | 272 µs | 1.1e+02× |
| merge20 | 10,000 | 1.99 µs | 269 µs | 1.4e+02× |
| merge20 | 1,000 | 1.83 µs | 243 µs | 1.3e+02× |
| mixed | 1,000,000 | 5.96 µs | 352 µs | 59× |
| mixed | 100,000 | 2.11 µs | 329 µs | 1.6e+02× |
| mixed | 10,000 | 1.63 µs | 327 µs | 2e+02× |
| mixed | 1,000 | 1.52 µs | 245 µs | 1.6e+02× |
| mixed-cp | 1,000,000 | 5.77 µs | 719 µs | 1.2e+02× |
| mixed-cp | 100,000 | 2.99 µs | 707 µs | 2.4e+02× |
| mixed-cp | 10,000 | 2.65 µs | 702 µs | 2.6e+02× |
| mixed-cp | 1,000 | 2.43 µs | 373 µs | 1.5e+02× |
| tree4 | 1,000,000 | 76 ms | 121 ms | 1.6× |
| tree4 | 100,000 | 4.39 ms | 8.28 ms | 1.9× |
| tree4 | 10,000 | 315 µs | 814 µs | 2.6× |
| tree4 | 1,000 | 32.1 µs | 107 µs | 3.3× |

**origin_merge**

| topology | n | bfs | grb t1 | grb/bfs t1 |
|---|---|---|---|---|
| chain | 1,000,000 | 26.8 ms | 4.24 s | 1.6e+02× |
| chain | 100,000 | 1.52 ms | 406 ms | 2.7e+02× |
| chain | 10,000 | 122 µs | 45.2 ms | 3.7e+02× |
| chain | 1,000 | 13 µs | 3.65 ms | 2.8e+02× |
| diamond8 | 1,000,000 | 41.1 ms | 1.35 s | 33× |
| diamond8 | 100,000 | 3.62 ms | 126 ms | 35× |
| diamond8 | 10,000 | 231 µs | 12.7 ms | 55× |
| diamond8 | 1,000 | 23.6 µs | 1.16 ms | 49× |
| merge20 | 1,000,000 | 10.9 µs | 68.5 µs | 6.3× |
| merge20 | 100,000 | 3 µs | 34.1 µs | 11× |
| merge20 | 10,000 | 1.72 µs | 25.1 µs | 15× |
| merge20 | 1,000 | 2.22 µs | 42.7 µs | 19× |
| mixed | 1,000,000 | 9.62 µs | 150 µs | 16× |
| mixed | 100,000 | 4.83 µs | 103 µs | 21× |
| mixed | 10,000 | 10.7 µs | 240 µs | 22× |
| mixed | 1,000 | 8.02 µs | 82.9 µs | 10× |
| mixed-cp | 1,000,000 | 5.6 µs | 107 µs | 19× |
| mixed-cp | 100,000 | 4.9 µs | 227 µs | 46× |
| mixed-cp | 10,000 | 1.73 µs | 34.6 µs | 20× |
| mixed-cp | 1,000 | 11.1 µs | 325 µs | 29× |
| tree4 | 1,000,000 | 11 µs | 96.7 µs | 8.8× |
| tree4 | 100,000 | 2.29 µs | 92.1 µs | 40× |
| tree4 | 10,000 | 1.38 µs | 74.8 µs | 54× |
| tree4 | 1,000 | 1.25 µs | 55.9 µs | 45× |

**union100**

| topology | n | bfs | grb t1 | grb/bfs t1 |
|---|---|---|---|---|
| chain | 1,000,000 | 33.9 ms | 307 ms | 9× |
| chain | 100,000 | 1.66 ms | 22.1 ms | 13× |
| chain | 10,000 | 119 µs | 2.19 ms | 18× |
| chain | 1,000 | 12.5 µs | 210 µs | 17× |
| diamond8 | 1,000,000 | 52.9 ms | 197 ms | 3.7× |
| diamond8 | 100,000 | 4.49 ms | 11.7 ms | 2.6× |
| diamond8 | 10,000 | 186 µs | 1.33 ms | 7.1× |
| diamond8 | 1,000 | 20.6 µs | 103 µs | 5× |
| merge20 | 1,000,000 | 76.6 µs | 1.39 ms | 18× |
| merge20 | 100,000 | 97.9 µs | 1.58 ms | 16× |
| merge20 | 10,000 | 41.7 µs | 357 µs | 8.6× |
| merge20 | 1,000 | 24.3 µs | 175 µs | 7.2× |
| mixed | 1,000,000 | 44.2 µs | 1.14 ms | 26× |
| mixed | 100,000 | 39.7 µs | 1.1 ms | 28× |
| mixed | 10,000 | 36.8 µs | 322 µs | 8.8× |
| mixed | 1,000 | 11.5 µs | 108 µs | 9.4× |
| mixed-cp | 1,000,000 | 68.1 µs | 2.77 ms | 41× |
| mixed-cp | 100,000 | 62.6 µs | 2.12 ms | 34× |
| mixed-cp | 10,000 | 30.2 µs | 414 µs | 14× |
| mixed-cp | 1,000 | 11.5 µs | 131 µs | 11× |
| tree4 | 1,000,000 | 37.2 µs | 201 µs | 5.4× |
| tree4 | 100,000 | 11.7 µs | 140 µs | 12× |
| tree4 | 10,000 | 7.84 µs | 91.9 µs | 12× |
| tree4 | 1,000 | 5.41 µs | 46.2 µs | 8.5× |

### Parameter sweep (n=100,000; median over sampled targets)

| sweep | param | op | bfs | grb t1 | grb/bfs t1 | grb t2 | grb/bfs t2 | grb t4 | grb/bfs t4 |
|---|---|---|---|---|---|---|---|---|---|
| chain |  | ancestors | 391 µs | 221 ms | 5.7e+02× | 228 ms | 5.8e+02× | 231 ms | 5.9e+02× |
| chain |  | descendants | 362 µs | 218 ms | 6e+02× | 227 ms | 6.3e+02× | 228 ms | 6.3e+02× |
| chain |  | common | 1.86 ms | 796 ms | 4.3e+02× | 805 ms | 4.3e+02× | 816 ms | 4.4e+02× |
| chain |  | union | 1.31 ms | 25.4 ms | 19× | 27.7 ms | 21× | 27.9 ms | 21× |
| chain |  | origin | 1.47 ms | 392 ms | 2.7e+02× | 398 ms | 2.7e+02× | 402 ms | 2.7e+02× |
| tree4 |  | ancestors | 979 ns | 77.3 µs | 79× | 85.7 µs | 88× | 89.6 µs | 92× |
| tree4 |  | descendants | 790 ns | 4.1 µs | 5.2× | 4.13 µs | 5.2× | 4.12 µs | 5.2× |
| tree4 |  | common | 3.6 µs | 168 µs | 47× | 185 µs | 51× | 195 µs | 54× |
| tree4 |  | union | 6.76 µs | 129 µs | 19× | 128 µs | 19× | 134 µs | 20× |
| tree4 |  | origin | 3.08 µs | 98.8 µs | 32× | 108 µs | 35× | 112 µs | 36× |
| diamond8 |  | ancestors | 1.59 ms | 76.8 ms | 48× | 78.4 ms | 49× | 79 ms | 50× |
| diamond8 |  | descendants | 962 µs | 83.9 ms | 87× | 86.7 ms | 90× | 89.8 ms | 93× |
| diamond8 |  | common | 4.76 ms | 255 ms | 54× | 258 ms | 54× | 263 ms | 55× |
| diamond8 |  | union | 5.11 ms | 15.2 ms | 3× | 15.8 ms | 3.1× | 16.7 ms | 3.3× |
| diamond8 |  | origin | 4.21 ms | 144 ms | 34× | 145 ms | 34× | 147 ms | 35× |
| depth | window=1 | ancestors | 1.87 µs | 377 µs | 2e+02× | 386 µs | 2.1e+02× | 416 µs | 2.2e+02× |
| depth | window=1 | descendants | 1.64 µs | 264 µs | 1.6e+02× | 285 µs | 1.7e+02× | 313 µs | 1.9e+02× |
| depth | window=1 | common | 4.71 µs | 523 µs | 1.1e+02× | 582 µs | 1.2e+02× | 623 µs | 1.3e+02× |
| depth | window=1 | union | 117 µs | 3.21 ms | 27× | 3.25 ms | 28× | 3.32 ms | 28× |
| depth | window=1 | origin | 14.3 µs | 807 µs | 56× | 845 µs | 59× | 867 µs | 60× |
| depth | window=8 | ancestors | 1.32 µs | 115 µs | 87× | 127 µs | 96× | 133 µs | 1e+02× |
| depth | window=8 | descendants | 1.07 µs | 93.4 µs | 87× | 106 µs | 99× | 111 µs | 1e+02× |
| depth | window=8 | common | 3.36 µs | 223 µs | 66× | 249 µs | 74× | 260 µs | 77× |
| depth | window=8 | union | 77.3 µs | 2.09 ms | 27× | 2.09 ms | 27× | 2.24 ms | 29× |
| depth | window=8 | origin | 12.3 µs | 417 µs | 34× | 456 µs | 37× | 446 µs | 36× |
| depth | window=64 | ancestors | 657 ns | 39.2 µs | 60× | 43.1 µs | 66× | 45.1 µs | 69× |
| depth | window=64 | descendants | 516 ns | 22.5 µs | 44× | 24.5 µs | 48× | 25.9 µs | 50× |
| depth | window=64 | common | 2.24 µs | 99.2 µs | 44× | 109 µs | 49× | 112 µs | 50× |
| depth | window=64 | union | 19.3 µs | 698 µs | 36× | 748 µs | 39× | 748 µs | 39× |
| depth | window=64 | origin | 5.58 µs | 148 µs | 27× | 158 µs | 28× | 165 µs | 30× |
| depth | window=1024 | ancestors | 587 ns | 30.5 µs | 52× | 33.6 µs | 57× | 35.2 µs | 60× |
| depth | window=1024 | descendants | 501 ns | 13.7 µs | 27× | 18.1 µs | 36× | 19.2 µs | 38× |
| depth | window=1024 | common | 2.34 µs | 115 µs | 49× | 128 µs | 55× | 134 µs | 58× |
| depth | window=1024 | union | 226 µs | 4.15 ms | 18× | 4.12 ms | 18× | 4.18 ms | 18× |
| depth | window=1024 | origin | 601 µs | 9.84 ms | 16× | 10.2 ms | 17× | 10.5 ms | 18× |
| depth | window=100000 | ancestors | 685 ns | 61.2 µs | 89× | 67.6 µs | 99× | 72.2 µs | 1.1e+02× |
| depth | window=100000 | descendants | 533 ns | 26 µs | 49× | 28.4 µs | 53× | 29.8 µs | 56× |
| depth | window=100000 | common | 3.53 µs | 478 µs | 1.4e+02× | 497 µs | 1.4e+02× | 539 µs | 1.5e+02× |
| depth | window=100000 | union | 59.6 µs | 1.7 ms | 29× | 1.73 ms | 29× | 1.75 ms | 29× |
| depth | window=100000 | origin | 91.7 µs | 1.46 ms | 16× | 1.54 ms | 17× | 1.54 ms | 17× |
| merge | p_merge=0 | ancestors | 426 ns | 34.9 µs | 82× | 38.1 µs | 90× | 40 µs | 94× |
| merge | p_merge=0 | descendants | 362 ns | 4.36 µs | 12× | 4.24 µs | 12× | 4.23 µs | 12× |
| merge | p_merge=0 | common | 1.83 µs | 53.6 µs | 29× | 59.8 µs | 33× | 63 µs | 34× |
| merge | p_merge=0 | union | 4.87 µs | 161 µs | 33× | 174 µs | 36× | 179 µs | 37× |
| merge | p_merge=0 | origin | 2.59 µs | 71.8 µs | 28× | 79.1 µs | 31× | 83.4 µs | 32× |
| merge | p_merge=0.1 | ancestors | 549 ns | 30.7 µs | 56× | 34.1 µs | 62× | 36.1 µs | 66× |
| merge | p_merge=0.1 | descendants | 538 ns | 5.63 µs | 10× | 5.85 µs | 11× | 5.63 µs | 10× |
| merge | p_merge=0.1 | common | 2.33 µs | 77.9 µs | 34× | 82 µs | 35× | 88.2 µs | 38× |
| merge | p_merge=0.1 | union | 6.72 µs | 283 µs | 42× | 290 µs | 43× | 317 µs | 47× |
| merge | p_merge=0.1 | origin | 3.38 µs | 108 µs | 32× | 116 µs | 34× | 124 µs | 37× |
| merge | p_merge=0.3 | ancestors | 706 ns | 45.3 µs | 64× | 49.6 µs | 70× | 53.1 µs | 75× |
| merge | p_merge=0.3 | descendants | 496 ns | 24 µs | 49× | 24.9 µs | 50× | 26.5 µs | 53× |
| merge | p_merge=0.3 | common | 2.35 µs | 110 µs | 47× | 130 µs | 55× | 129 µs | 55× |
| merge | p_merge=0.3 | union | 19.7 µs | 782 µs | 40× | 788 µs | 40× | 916 µs | 47× |
| merge | p_merge=0.3 | origin | 5.94 µs | 176 µs | 30× | 196 µs | 33× | 185 µs | 31× |
| merge | p_merge=0.6 | ancestors | 1.53 µs | 91.5 µs | 60× | 98.6 µs | 64× | 102 µs | 67× |
| merge | p_merge=0.6 | descendants | 8.92 µs | 596 µs | 67× | 601 µs | 67× | 623 µs | 70× |
| merge | p_merge=0.6 | common | 3.22 µs | 149 µs | 46× | 161 µs | 50× | 167 µs | 52× |
| merge | p_merge=0.6 | union | 2.17 ms | 8.21 ms | 3.8× | 8.18 ms | 3.8× | 8.7 ms | 4× |
| merge | p_merge=0.6 | origin | 609 µs | 3.03 ms | 5× | 3.12 ms | 5.1× | 3.37 ms | 5.5× |
| merge_size | merge_in=2-4 | ancestors | 792 ns | 31.3 µs | 40× | 34 µs | 43× | 35.4 µs | 45× |
| merge_size | merge_in=2-4 | descendants | 722 ns | 4.25 µs | 5.9× | 4.25 µs | 5.9× | 4.24 µs | 5.9× |
| merge_size | merge_in=2-4 | common | 3.14 µs | 51.8 µs | 16× | 58.7 µs | 19× | 60.3 µs | 19× |
| merge_size | merge_in=2-4 | union | 8.78 µs | 268 µs | 31× | 278 µs | 32× | 292 µs | 33× |
| merge_size | merge_in=2-4 | origin | 3.92 µs | 110 µs | 28× | 122 µs | 31× | 123 µs | 31× |
| merge_size | merge_in=5-10 | ancestors | 918 ns | 39 µs | 42× | 42.2 µs | 46× | 45.3 µs | 49× |
| merge_size | merge_in=5-10 | descendants | 887 ns | 18.4 µs | 21× | 19.9 µs | 22× | 21.1 µs | 24× |
| merge_size | merge_in=5-10 | common | 3.03 µs | 55.8 µs | 18× | 60.3 µs | 20× | 64.8 µs | 21× |
| merge_size | merge_in=5-10 | union | 18.6 µs | 509 µs | 27× | 555 µs | 30× | 548 µs | 30× |
| merge_size | merge_in=5-10 | origin | 7.2 µs | 147 µs | 20× | 160 µs | 22× | 165 µs | 23× |
| merge_size | merge_in=10-20 | ancestors | 895 ns | 30.7 µs | 34× | 33.3 µs | 37× | 35.6 µs | 40× |
| merge_size | merge_in=10-20 | descendants | 1.06 µs | 36.3 µs | 34× | 39.4 µs | 37× | 42.2 µs | 40× |
| merge_size | merge_in=10-20 | common | 2.98 µs | 55.5 µs | 19× | 61 µs | 20× | 62.7 µs | 21× |
| merge_size | merge_in=10-20 | union | 27.7 µs | 772 µs | 28× | 688 µs | 25× | 799 µs | 29× |
| merge_size | merge_in=10-20 | origin | 14.4 µs | 223 µs | 16× | 235 µs | 16× | 238 µs | 17× |
| checkpoints |  | ancestors | 580 ns | 72.4 µs | 1.2e+02× | 79.6 µs | 1.4e+02× | 83.5 µs | 1.4e+02× |
| checkpoints |  | descendants | 484 ns | 40.3 µs | 83× | 44.5 µs | 92× | 45.4 µs | 94× |
| checkpoints |  | common | 1.69 µs | 144 µs | 85× | 157 µs | 93× | 163 µs | 96× |
| checkpoints |  | union | 25.7 µs | 1.43 ms | 56× | 1.87 ms | 73× | 1.67 ms | 65× |
| checkpoints |  | origin | 4.25 µs | 135 µs | 32× | 146 µs | 34× | 153 µs | 36× |

**grb/bfs latency ratio by max frontier width** (median over queries; <1× means GraphBLAS is faster)

| max frontier | queries | t1 | t2 | t4 |
|---|---|---|---|---|
| 1 | 972 | 44× | 49× | 51× |
| 2–10 | 938 | 57× | 62× | 66× |
| 11–100 | 1012 | 47× | 50× | 53× |
| 101–1k | 352 | 24× | 24× | 25× |
| >1k | 180 | 3.9× | 4× | 3.9× |

**union_ancestors by seed count** (1 thread, median over queries, all sweep graphs)

| bucket | queries | bfs | grb | grb/bfs |
|---|---|---|---|---|
| 1 | 160 | 980 ns | 77.3 µs | 67× |
| 10 | 160 | 6.22 µs | 310 µs | 55× |
| 100 | 160 | 76.4 µs | 2.49 ms | 24× |
| 1000 | 160 | 1.21 ms | 4.28 ms | 3.3× |

**origin of a new tx's inputs, by input count** (1 thread, median over queries, all sweep graphs)

| bucket | queries | bfs | grb | grb/bfs |
|---|---|---|---|---|
| 10 | 320 | 6.38 µs | 183 µs | 33× |
| 20 | 320 | 11.1 µs | 264 µs | 25× |

**common_ancestors by shared ancestry (Jaccard of the two ancestor sets)** (1 thread, median over queries, all sweep graphs)

| bucket | queries | bfs | grb | grb/bfs |
|---|---|---|---|---|
| 0 | 544 | 2.85 µs | 93.2 µs | 37× |
| (0, 0.25] | 89 | 3.43 µs | 157 µs | 48× |
| (0.25, 0.75] | 83 | 3.83 µs | 228 µs | 54× |
| (0.75, 1] | 84 | 1.9 ms | 283 ms | 94× |

**Cost per BFS level** (median latency / (levels + 1), 1 thread; ancestors, descendants, union and origin)

| sweep | bfs per level | grb per level |
|---|---|---|
| chain | 9.45 ns | 4.38 µs |
| tree4 | 206 ns | 8.22 µs |
| diamond8 | 108 ns | 5.24 µs |
| depth | 199 ns | 10.6 µs |
| merge | 239 ns | 9.28 µs |
| merge_size | 333 ns | 8.72 µs |
| checkpoints | 148 ns | 8.98 µs |

