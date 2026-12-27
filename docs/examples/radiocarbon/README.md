# Radiocarbon dating: an example lab with real data

Published measurements to click through in PULSE. Nothing here is invented, and the window shows no "Made-up test data" mark.

```
cargo run -p pulse-ui --release -- docs/examples/radiocarbon/radiocarbon.solution.json --map docs/examples/radiocarbon/local.json
```

Run it from the PULSE folder. After that, `cargo run -p pulse-ui --release` opens the same lab again.

## What is inside

| Project | Experiment | What the numbers show |
|---|---|---|
| Known age, 1949 | Six samples of known age | All six averages are within 10%. Two of 18 single counts are over: +10.1% and -12.6%, both from the tombs of Zoser and Sneferu |
| Known age, 1949 | Same samples, newer half-life | With 5730 years one count is over; the other falls to 9.97% |
| Tree rings, 2020 | Every 500 and every 50 years | Every 500th year of the last 9,000 is within 10%. Every 50th year shows peaks over it, 10.5% at 7,150 years ago |
| Tree rings, 2020 | The range named in 1949 | The level is over 10% from 10,000 years back and 43% at 20,000 |

The rule `exp-v1` compares a measured fraction with exp(s), where s is minus the age over the mean life. For the tree rings the difference it calculates is the quantity published as Delta 14C, in percent.

## The files of an experiment

| File | What it holds |
|---|---|
| `<name>.csv` | One row for each point: `id`, `age` in years, `s`, `observed` and, when there are two views, `grid` |
| `<name>.json` | The contract: the claim, the rule, the limit, the views and the digest of the CSV |
| `<name>.data.json` | What the columns are. A chart can label its horizontal axis with `age`; rules and verdicts read only the contract and its `s` and `observed` |
| `<name>.history.json` | Only for two experiments: the steps, the versions of the claim's scope, the runs and the results. Each scope says `covers: range` |

`age` is the known age of the wood in the 1949 data and the calendar age before 1950 in the tree rings.

## Sources

- J. R. Arnold and W. F. Libby, "Age Determinations by Radiocarbon Content: Checks with Samples of Known Age", Science 110, 678-680, 23 December 1949, [doi:10.1126/science.110.2869.678](https://doi.org/10.1126/science.110.2869.678). Table 1 was typed from an [online copy of the text](http://www.pereplet.ru/gorm/fomenko/libby.htm), not from the printed page.
- P. J. Reimer et al., "The IntCal20 Northern Hemisphere radiocarbon age calibration curve (0-55 cal kBP)", Radiocarbon 62, 2020, [doi:10.1017/RDC.2020.41](https://doi.org/10.1017/RDC.2020.41), CC BY 4.0. Data: [intcal20.14c](https://intcal.org/curves/intcal20.14c). Changed here: every 50th or 1000th year only, with the age written as a fraction.
- The steps for 1958 (de Vries) and 1966 (Stuiver and Suess) follow ["Evolution of radiocarbon calibration"](https://www.cambridge.org/core/product/47E0C56603AEAD861D7A8ABCAE3BCD27/core-reader), Radiocarbon, 2021.

## What we chose

- **The limit of 10%** comes from the 1949 paper, which says it about the cosmic ray intensity. The wording of all claims is ours.
- **New wood has 12.5 counts per minute per gram.** The paper's "expected" column implies 12.49 to 12.58.
- **The narrowing to 9,000 years**, the steps EX-1 to EX-3, the runs, the results and the status words are this example's, not the authors'.
- The copy of Table 1 lists 18 single counts, while the paper's text speaks of 17. The five counts for Zoser and Sneferu are compared at their common age of 4600 years, as the paper does with their average.

## Making the files again

Download the curve file, then run `python docs/examples/radiocarbon/build.py <intcal20.14c>`.
