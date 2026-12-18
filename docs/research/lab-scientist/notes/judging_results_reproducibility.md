# How scientists judge whether a result can be trusted, and what the reproducibility literature says they miss

Source-handling convention. Items without a mark were read or confirmed in this session, in full text, abstract or a search summary of the primary source. Items marked † are cited from well-known peer-reviewed sources by DOI but were **not re-fetched in this session**. Their figures are believed correct but should be spot-checked before quoting in a final report. "Opinion" marks commentaries, editorials and proposals that are not empirical studies. Inferences for the PULSE interface are kept in the Inferences subsections only.

---

## 1. The checklist: what experienced scientists check first in a result

### Takeaway
No empirical study was found that records the order in which experts actually inspect a plot, table or fit. What exists is codified consensus: journal checklists (ARRIVE 2.0, MDAR, the Nature reporting summary, CONSORT and the EQUATOR collection) and expert "red flag" lists. Across all of them, the same core items recur: what N is and what unit it counts; whether replicates are independent (biological rather than technical); whether controls exist; whether allocation was randomised and assessment blinded; what data were excluded and why; which test was used and whether it was one- or two-sided; effect size with uncertainty, not a bare p-value; and whether the analysis was planned in advance. The large meta-research studies show these same items are the ones most often missing from published papers.

### Cited Findings

**Expert heuristic lists (codified, mostly opinion or tutorial)**
- Begley's "six red flags for suspect work" (Nature comment, opinion): (1) were experiments performed blinded? (2) were basic experiments repeated? (3) were all results presented? (4) were there positive and negative controls? (5) were reagents validated? (6) were statistical tests appropriate? — [Begley 2013, Nature 497:433 †](https://doi.org/10.1038/497433a)
- Begley & Ellis (Amgen) reported that reproducible studies differed from the rest in attention to controls, reagents, investigator bias and description of the complete data set. Non-reproducible ones typically had no blinded analysis and showed a single experiment (for example one Western blot) as representative. Some authors admitted showing experiments that supported the hypothesis but did not reflect the whole data set (paraphrase of the paper's text †) — [Begley & Ellis 2012, Nature 483:531](https://doi.org/10.1038/483531a)
- A tutorial for reviewers lists ten common statistical mistakes: absence of an adequate control condition or group; comparing two effects without directly testing the difference ("differential significance"); inflating the units of analysis; spurious correlations, for example those driven by outliers; small samples; circular analysis; flexibility of analysis (p-hacking); failure to correct for multiple comparisons; over-interpreting non-significant results; and confusing correlation with causation. For each mistake the authors explain how a referee can detect it. Search confirmed the article and some items; the full-text fetch was blocked, so the item titles are as recalled, † — [Makin & Orban de Xivry 2019, eLife 8:e48175](https://elifesciences.org/articles/48175)
- The NINDS "core set" for preclinical reporting covers randomisation, blinding, sample-size estimation and data handling (inclusion and exclusion criteria, outliers) — [Landis et al. 2012, Nature 490:187 †](https://doi.org/10.1038/nature11556)
- Eight rules for reading error bars: say what the bars are (SD, SE or CI); state n; show bars only for independently repeated experiments, never for technical replicates; use inferential bars (SE or CI) for comparisons; and know the overlap and gap rules for 95% CI and SE bars. For repeated-measures designs, bars on group means cannot be used to judge the within-subject comparison — [Cumming, Fidler & Vaux 2007, J Cell Biol 177:7 †](https://doi.org/10.1083/jcb.200611141)

**Replicates: biological versus technical, and what N is**
- N increases only with independent replication of the correct pair of experimental unit and intervention. The authors separate the biological, experimental and observational units. Their example is one cell line tested on 3 days with several wells and many cells: is N the days, wells, cells, or 1? — [Lazic, Clarke-Williams & Munafò 2018, PLOS Biol](https://pmc.ncbi.nlm.nih.gov/articles/PMC5902037)
- In a random sample of animal studies from 2011–2016 where treatment was given to parents and effects measured in offspring, only 22% replicated the correct unit, 46% showed pseudoreplication and 32% gave too little information to judge — [Lazic et al. 2018](https://pmc.ncbi.nlm.nih.gov/articles/PMC5902037)
- Technical replicates estimate measurement or protocol noise. Biological replicates estimate biological variation and are needed to generalise beyond the sample — [Blainey, Krzywinski & Altman 2014, Nat Methods "Points of significance: Replication" †](https://doi.org/10.1038/nmeth.3091); see also [Vaux, Fidler & Cumming 2012, EMBO Rep †](https://doi.org/10.1038/embor.2012.36)

**Controls, randomisation, blinding: how often they are missing**
- Of 271 animal-research publications, 87% did not report random allocation and 86% did not report blinding. Only 59% stated the hypothesis or objective together with the number and characteristics of the animals — [Kilkenny et al. 2009, PLOS ONE †](https://doi.org/10.1371/journal.pone.0007824)
- In the Reproducibility Project: Cancer Biology, none of the original animal experiments (36 effects, 15 experiments) reported blinding. One experiment reported randomisation and none reported an a priori sample-size calculation — [Errington et al. 2021, eLife (replication outcomes)](https://pmc.ncbi.nlm.nih.gov/articles/PMC8651293/)

**Reagent and material identity, a wet-lab "control" that is often skipped**
- Cell-line misidentification and cross-contamination are estimated at 15–36%. Only about one-third of labs test cell-line identity, although an STR test costs about US$200 — [Freedman, Cockburn & Simcoe 2015, PLOS Biol](https://journals.plos.org/plosbiology/article?id=10.1371/journal.pbio.1002165)
- 32,755 articles reported research on misidentified cell lines, and these articles were cited by more than 500,000 papers — [Horbach & Halffman 2017, PLOS ONE †](https://doi.org/10.1371/journal.pone.0186281)
- In 238 papers across 84 journals, 54% of research resources (antibodies, cell lines, organisms, constructs, knockdown reagents) could not be uniquely identified — [Vasilevsky et al. 2013, PeerJ †](https://doi.org/10.7717/peerj.148)
- The "five pillars" of antibody validation are genetic, orthogonal, independent-antibody, tagged-protein expression and immunocapture-MS strategies — [Uhlen et al. 2016, Nat Methods †](https://doi.org/10.1038/nmeth.3995)

**Calibration and instrument drift**
- In untargeted mass-spectrometry metabolomics, community guidance prescribes system-suitability samples, pooled QC samples injected throughout the run to model and correct within- and between-batch drift, and reporting of QC metrics — [Broadhurst et al. 2018, Metabolomics 14:72 †](https://doi.org/10.1007/s11306-018-1367-3)
- Metrology frames a result as a value with a stated uncertainty budget: Type A, evaluated statistically, and Type B, from calibration certificates, specifications and drift. Traceability to calibrated standards is part of the result — [JCGM 100:2008 (GUM) †](https://www.bipm.org/documents/20126/2071204/JCGM_100_2008_E.pdf)

**Batch effects**
- Batch effects (processing date, reagent lot, technician, instrument) are widespread in high-throughput data. They become fatal when batch is confounded with the biological variable of interest, and they are often not reported — [Leek et al. 2010, Nat Rev Genet 11:733 †](https://doi.org/10.1038/nrg2825)
- One lab found its protocols had "gradually diverged" after staff turnover; it stopped new work to re-synchronise — anecdote in [Baker 2016, Nature 533:452](https://www.nature.com/articles/533452a)

**Outliers and exclusions**
- Removing outliers with ad hoc rules (for example |z|>2) inflates the Type I error rate — [Bakker & Wicherts 2014, Psychol Methods †](https://doi.org/10.1037/met0000014)
- Excluding outliers separately within each condition, which is hypothesis-dependent, inflates false positives sharply. Exclusion rules must be blind to the hypothesis — [André 2022, J Exp Psychol Gen †](https://doi.org/10.1037/xge0001069)
- Unreported animal loss (attrition) acts as selection bias. Simulations starting from 8 animals per group showed that biased removal of data contrary to the expected effect distorts results, and the authors recommend ARRIVE-compliant reporting of losses — [Holman et al. 2016, PLOS Biol](https://pmc.ncbi.nlm.nih.gov/articles/PMC4699644)
- In preregistered studies, undisclosed deviations concerned mainly sample size, exclusion criteria and statistical analysis — [Claesen et al. 2021, R Soc Open Sci](https://pmc.ncbi.nlm.nih.gov/articles/PMC8548785)

**Units and thresholds**
- The Nature reporting summary asks for "the exact sample size (n) for each experimental group/condition, given as a discrete number and unit of measurement" — [Nature Portfolio reporting summary, example filled template (2023)](https://media.springernature.com/original/springer-static/esm/art%3A10.1038%2Fs41526-023-00310-2/MediaObjects/41526_2023_310_MOESM1_ESM.pdf)
- "Inflating the units of analysis" (treating cells, trials or measurements as independent N) is one of the ten common mistakes — [Makin & Orban de Xivry 2019 †](https://elifesciences.org/articles/48175)
- On thresholds, a 72-author proposal to move the default threshold from p<0.05 to p<0.005 for new discoveries (opinion or proposal) — [Benjamin et al. 2018, Nat Hum Behav †](https://doi.org/10.1038/s41562-017-0189-z) — was answered by a call to justify alpha per study rather than use any fixed threshold (opinion) — [Lakens et al. 2018, Nat Hum Behav †](https://doi.org/10.1038/s41562-018-0311-x)

**Effect size versus p-value, and uncertainty** (see also Section 5)
- "A p-value, or statistical significance, does not measure the size of an effect or the importance of a result" (principle 5 of 6) — [ASA statement, Wasserstein & Lazar 2016 †](https://doi.org/10.1080/00031305.2016.1154108)
- Replication effect sizes in cancer biology were a median 85% smaller than the originals (0.43 vs 2.96). 97% of numerical replication effects were smaller than the original. Statistical "success" therefore says little about magnitude — [Errington et al. 2021](https://pmc.ncbi.nlm.nih.gov/articles/PMC8651293/)

**Planned in advance?**
- Preregistration separates prediction (hypothesis and analysis fixed before seeing data) from postdiction (generated after seeing data). Both are legitimate, but presenting postdiction as prediction inflates confidence — [Nosek et al. 2018, PNAS †](https://doi.org/10.1073/pnas.1708274114)
- 17 of 30 (57%) large NHLBI trials published before 2000 showed significant benefit. After prospective registration became mandatory in 2000, only 2 of 25 (8%) did — [Kaplan & Irvin 2015, PLOS ONE †](https://doi.org/10.1371/journal.pone.0132382)

**Journal and reporting checklists (structure)**
- ARRIVE 2.0 "Essential 10": study design, sample size, inclusion and exclusion criteria, randomisation, blinding, outcome measures, statistical methods, experimental animals, experimental procedures, results. A further "Recommended Set" covers context such as the protocol and data access — [Percie du Sert et al. 2020, PLOS Biol †](https://doi.org/10.1371/journal.pbio.3000410)
- MDAR has four domains (Materials, Design, Analysis, Reporting), with minimum requirements and best-practice recommendations organised around accessibility, identification and characterisation. The checklist is optional for authors, editors and reviewers. It was piloted on 289 manuscripts at 13 journals, including PNAS, Science and eLife. It complements specialist standards such as ARRIVE and does not replace them — [Macleod et al. 2021, PNAS](https://pmc.ncbi.nlm.nih.gov/articles/PMC8092464); [ScienceDaily](https://www.sciencedaily.com/releases/2021/04/210426140912.htm); [eLife](https://elifesciences.org/inside-elife/2e04157e/elife-latest-the-mdar-framework-a-new-tool-for-life-sciences-reporting)
- The Nature reporting summary has a statistics block: exact n per group; whether measurements came from distinct samples or repeated measures; the test and whether it is one- or two-sided; covariates; multiple-comparison corrections; central tendency with variation or uncertainty; test statistic, degrees of freedom, exact p; effect-size estimates. A life-sciences design block covers sample-size rationale, data exclusions, replication, randomisation and blinding. Disclosure is mandatory even when the answer is "not done". The summary focuses on "sources of experimental variability … poorly reported" — [Nature editorial 2017](https://www.nature.com/articles/546008a); [example template](https://media.springernature.com/original/springer-static/esm/art%3A10.1038%2Fs41526-023-00310-2/MediaObjects/41526_2023_310_MOESM1_ESM.pdf)
- CONSORT 2010 for randomised trials is a 25-item checklist plus a flow diagram tracking participants through enrolment, allocation, follow-up and analysis — [Schulz et al. 2010, BMJ †](https://doi.org/10.1136/bmj.c332). The EQUATOR Network indexes several hundred reporting guidelines (CONSORT, STROBE, PRISMA, ARRIVE, TRIPOD and others) — [EQUATOR Network](https://www.equator-network.org/)

**Do checklists change behaviour? Mixed evidence**
- After Nature introduced its checklist, the share of Nature-journal papers fully reporting randomisation, blinding, sample-size calculation and exclusions rose from about 0% to about 16%, with no change in comparator journals (moderate confidence in exact figures, †) — [NPQIP Collaborative Group 2019, BMJ Open Science](https://doi.org/10.1136/bmjos-2017-000035)
- A randomised trial at PLOS ONE found that requiring a completed ARRIVE checklist did not meaningfully improve full ARRIVE compliance, which stayed very low in both arms (†, moderate confidence) — [Hair et al. 2019, Res Integr Peer Rev](https://doi.org/10.1186/s41073-019-0069-3)
- In the Baker survey, "journal checklists" was the lowest-ranked of 11 remedies, though it still had 69% endorsement. "More robust experimental design", "better statistics" and "better mentorship" each drew nearly 90% — [Baker 2016](https://www.nature.com/articles/533452a)

### Inferences
- The recurring items form a de facto checklist that a claim view could expose as structured fields, each with an explicit "not done / not reported" state rather than silence. The Nature summary's rule that negative disclosure is mandatory is the model. Candidate fields: unit of N and how many; replicate type (biological or technical); controls (positive and negative, present or absent); randomisation; blinding; exclusions with rule, count, and whether the rule was fixed before unblinding; reagent and instrument identity with calibration or QC; batch structure; test and sidedness; effect size with CI; preregistered or exploratory.
- Checklists alone change behaviour weakly (Hair 2019; Baker's low ranking). A tool that fills these fields automatically from the record, or makes missing fields visible at the point of judgment, is more promising than a form to fill in. This is an inference, not tested.
- "What is N?" is the item most easily hidden by tools, because software counts rows rather than independent units. The interface should show N together with its unit.

### Gaps
- No empirical study was found that observes the order in which experts inspect a result (for example eye-tracking or think-aloud studies of reviewers). The "check first" ordering is therefore not evidence-based. The checklists encode consensus about what matters, not observed behaviour.
- No meta-research was found that quantifies how often calibration or instrument drift is checked or reported in published wet-lab papers. Guidance exists, but prevalence data do not.
- No systematic study of physical-unit errors in published science was found. The Mars Climate Orbiter loss (1999, pound-force-seconds against newton-seconds) is an engineering anecdote, not meta-research.
- The Makin & Orban de Xivry list could not be fetched verbatim (site blocked automated fetch). Item titles are as recalled.

---

## 2. Reproducibility failures: what surveys and replication projects report about causes, and which are missing-information problems

### Takeaway
Large replication projects find that a minority of high-profile findings replicate cleanly and that effect sizes shrink by half or more. The surveys and audits point to two clusters of causes. The first is incentives and selective reporting (pressure to publish, selective reporting, low power). The second is missing information: unreported protocols, unshared data and code, unidentifiable or invalid reagents, and unreported analysis choices. The Reproducibility Project: Cancer Biology is the strongest direct evidence for the second cluster. None of its 193 planned experiments could be designed from the paper alone.

### Cited Findings

**Baker 2016, Nature survey (n = 1,576, self-selected online respondents)**
- 52% answered "yes, a significant crisis", 38% "a slight crisis", 3% "no crisis" and 7% "don't know" — [Baker 2016](https://www.nature.com/articles/533452a)
- More than 70% had failed to reproduce another scientist's experiment and more than half had failed to reproduce their own. Fewer than 31% thought failure to reproduce means the published result is probably wrong. 73% believed that at least half of the papers in their field can be trusted, with physicists and chemists most confident — [Baker 2016](https://www.nature.com/articles/533452a)
- Fewer than 20% had ever been contacted by someone unable to reproduce their work. Reaching out risks appearing "incompetent or accusatory" — [Baker 2016](https://www.nature.com/articles/533452a)
- Causes: more than 60% said pressure to publish and selective reporting "always/often" contribute. More than half named insufficient replication in the original lab, poor oversight or mentoring, and low statistical power or poor analysis. The other factors charted were methods or code unavailable, poor experimental design, raw data unavailable from the original lab, fraud and insufficient peer review. Fewer pointed to reagent variability or specialised techniques — [Baker 2016](https://www.nature.com/articles/533452a)
- About one-third of labs had taken concrete steps in the past 5 years (41% in medicine, 24% in physics and engineering). The most common was having someone else in the lab redo the work, then better documentation and standardisation. One researcher estimated reproducibility work adds about 30% to project time; a graduate student said it doubles time and materials — [Baker 2016](https://www.nature.com/articles/533452a)
- Respondents by discipline: biology 703, chemistry 106, earth and environment 95, medicine 203, physics and engineering 236, other 233. The authors caveat that the sample "probably selected for respondents who are more receptive to and aware of concerns about reproducibility" — [Baker 2016](https://www.nature.com/articles/533452a)

**Reproducibility Project: Cancer Biology (Errington et al. 2021)**
- Planned: 193 experiments from 53 high-impact papers. Completed: 50 experiments from 23 papers, giving 158 effects — [Errington et al. 2021, "Challenges…"](https://elifesciences.org/articles/67995); [replication outcomes](https://pmc.ncbi.nlm.nih.gov/articles/PMC8651293/)
- **Missing information:** none of the 193 experiments was described in enough detail to design a protocol without asking the authors. Data needed to compute effect sizes were publicly available for 4 of 193 experiments, and could not be obtained even after contacting the authors for 68%. Authors were "very/extremely helpful" for 41% of experiments and unhelpful or unresponsive for 32%. 67% of peer-reviewed replication protocols needed modification during execution, and only 41% of those modifications could be implemented — [Errington et al. 2021, eLife 10:e67995](https://elifesciences.org/articles/67995)
- **Outcomes:** the median replication effect was 85% smaller than the original (0.43 vs 2.96). Success rates for positive original effects depended on the criterion:
  - same direction: 79%;
  - direction plus significance: 43%;
  - original effect inside the replication's 95% CI: 18%;
  - replication effect inside the original's CI: 43%;
  - inside the 95% prediction interval: 58%;
  - significant meta-analysis: 62%;
  - majority of the five criteria: 40%. 13% met all five and 22% met none.
  
  Null original effects "replicated" on the majority of criteria in 80% of cases. Combined success was 46% (51 of 112) — [Errington et al. 2021](https://pmc.ncbi.nlm.nih.gov/articles/PMC8651293/)

**Open Science Collaboration 2015 (psychology)**
- 100 replications: 97% of originals were significant against 36% of replications. The mean replication effect size (r about 0.20) was about half the original (r about 0.40). 47% of original effects fell inside the replication's 95% CI, and 39% were subjectively rated as replicated — [Open Science Collaboration 2015, Science 349:aac4716 †](https://doi.org/10.1126/science.aac4716)

**Industry replication attempts (commentaries, not peer-reviewed studies with methods)**
- Amgen confirmed 6 of 53 "landmark" preclinical cancer findings (11%). This is a commentary: the data and the list of papers were not released, so the figure is not independently verifiable — [Begley & Ellis 2012](https://doi.org/10.1038/483531a); [National Academies workshop summary](https://www.nationalacademies.org/read/21835)
- At Bayer, in-house data matched published data in only about 20–25% of 67 target-validation projects (commentary) — [Prinz, Schlange & Asadullah 2011, Nat Rev Drug Discov †](https://doi.org/10.1038/nrd3439-c1)

**Freedman, Cockburn & Simcoe 2015 (cost)**
- Cumulative irreproducibility is estimated at more than 50%: midpoint 53.3%, bounds 18–88.5%. Applied to US$56.4B of US preclinical spending this gives about US$28B a year, with a cost range of roughly $10–50B — [Freedman et al. 2015, PLOS Biol](https://journals.plos.org/plosbiology/article?id=10.1371/journal.pbio.1002165); [Nature news](https://doi.org/10.1038/nature.2015.17711)
- By category: biological reagents and reference materials 36%, study design 28%, data analysis and reporting 26%, laboratory protocols the remainder (about 11%, †) — [Nature news on Freedman 2015](https://doi.org/10.1038/nature.2015.17711)
- Author caveats: few underlying studies, inconsistent definitions, extrapolation from clinical estimates. The figure is "a reasonable starting point for further debate", and irreproducible work is not necessarily zero-value. Freedman agreed the $28B "doesn't represent wasted effort" — [Freedman et al. 2015](https://journals.plos.org/plosbiology/article?id=10.1371/journal.pbio.1002165); [NPR](https://www.npr.org/transcripts/413140503)

**Missing information in the literature at large**
- Of 441 randomly sampled biomedical articles (2000–2014), only one shared a full protocol and none made all raw data available — [Iqbal et al. 2016, PLOS Biol †](https://doi.org/10.1371/journal.pbio.1002333)
- For 204 computational articles in Science after its code and data policy, artifacts could be obtained for 44% and findings reproduced for 26% — [Stodden, Seiler & Ma 2018, PNAS †](https://doi.org/10.1073/pnas.1708290115)
- 241 fMRI papers used 223 unique analysis pipelines, and many failed to report key design and analysis parameters — [Carp 2012, NeuroImage †](https://doi.org/10.1016/j.neuroimage.2012.07.004)
- An evaluation of a mandatory open-data policy at the journal Cognition found that the policy increased the frequency and quality of data sharing, and analytic reproducibility checks found no clear sign that original conclusions were seriously affected (see Gaps for the figures) — [Hardwicke et al. 2018, R Soc Open Sci](https://doi.org/10.1098/rsos.180448)

**Low power as an amplifier**
- The median statistical power in neuroscience studies was about 21%, inflating both false positives and effect-size estimates (the "winner's curse") — [Button et al. 2013, Nat Rev Neurosci †](https://doi.org/10.1038/nrn3475)

### Inferences
- Causes that are missing-information problems, and that a recording tool could address directly: protocol detail (RP:CB, Iqbal); raw data and code (RP:CB 4/193, Stodden 44%/26%, Baker factors); reagent identity and validation (Freedman's 36%, Vasilevsky's 54%); unreported analysis parameters (Carp); unreported exclusions and attrition (Holman); and selective reporting, which is information withheld about the other results.
- Causes that are not information problems and that a tool cannot fix: incentives, low power and design flaws. A tool can still surface them, for example by showing the planned N against the achieved N, or a power estimate beside the claim.
- RP:CB's five criteria give rates from 18% to 79% for the same data. "Replicated?" is a definitional choice. A claims interface should state which criterion a "pass" uses.

### Gaps
- The exact Hardwicke 2018 figures (how many articles were reproducible with and without author assistance) could not be retrieved in this session.
- The 2017 internal Nature author survey reportedly put selective reporting at 66%, the top factor. It was seen only in a search summary and was not verified.
- No large survey was found that separates computational from wet-lab causes within the same instrument. Baker's sample is dominated by biology (703 of 1,576).

---

## 3. Researcher degrees of freedom: p-hacking, HARKing, forking paths; preregistration and registered reports; what a tool must record

### Takeaway
Undisclosed analytic flexibility can push false-positive rates from a nominal 5% to above 60%. It does not need intent: the garden of forking paths operates even when each choice looks reasonable given the data at hand. Independent teams given the same data and question reach divergent conclusions. Preregistration and registered reports fix choices before data are seen. The evidence shows a large drop in positive-result rates when they are used, but also that preregistrations are frequently deviated from without disclosure. The key variable is when each choice was made relative to seeing the outcome data, and that is exactly what ordinary records lose.

### Cited Findings
- **p-hacking demonstration.** Combining four common flexible choices (two correlated DVs, adding 10 observations per cell after looking, controlling for gender, dropping one of three conditions) raised the false-positive rate from 5% to 60.7% — [Simmons, Nelson & Simonsohn 2011, Psychol Sci †](https://doi.org/10.1177/0956797611417632). Their proposed disclosure statement, the "21-word solution", reads: "We report how we determined our sample size, all data exclusions (if any), all manipulations, and all measures in the study" — [Simmons et al. 2012, SSRN †](https://doi.org/10.2139/ssrn.2160588)
- **Garden of forking paths.** Multiple comparisons can be a problem "even when there is no 'fishing expedition' or 'p-hacking' and the research hypothesis was posited ahead of time". The analysis chosen is contingent on the data observed, so the "same" test would have been run differently on different data — [Gelman & Loken 2013 (working paper) †](http://www.stat.columbia.edu/~gelman/research/unpublished/p_hacking.pdf)
- **HARKing** (Hypothesizing After the Results are Known) means presenting a post hoc hypothesis as if it were a priori — [Kerr 1998, Pers Soc Psychol Rev †](https://doi.org/10.1207/s15327957pspr0203_4)
- **Prevalence of questionable research practices.** Survey of 5,964 psychologists (2,155 responded), with half given a Bayesian truth-serum incentive. Self-admission rates were high: items included failing to report all DVs, collecting more data after checking significance, excluding data after looking at the impact, and reporting an unexpected finding as predicted. Truth incentives raised admissions, especially for less defensible practices — [John, Loewenstein & Prelec 2012, Psychol Sci](https://www.cmu.edu/dietrich/sds/docs/loewenstein/MeasPrevalQuestTruthTelling.pdf); [BPS summary](https://www.bps.org.uk/research-digest/questionable-research-practices-are-rife-psychology-survey-suggests). A critique argues these prevalence figures are inflated by question wording; asking about frequency yields much lower estimates — [Fiedler & Schwarz 2016, Soc Psychol Personal Sci †](https://doi.org/10.1177/1948550615612150)
- **Many-analysts studies.** 29 teams (61 analysts) were given one dataset and one question: do soccer referees give more red cards to dark-skinned players? Odds ratios ranged from 0.89 to 2.93; 20 teams (69%) found a significant positive effect and 9 did not — [Silberzahn et al. 2018, AMPPS †](https://doi.org/10.1177/2515245917747646). In NARPS, 70 teams analysed the same fMRI data. No two teams used identical workflows, and conclusions on the 9 hypotheses varied substantially — [Botvinik-Nezer et al. 2020, Nature †](https://doi.org/10.1038/s41586-020-2314-9)
- **Size of the analysis space.** Combining common fMRI preprocessing and analysis options yields 6,912 unique pipelines — [Carp 2012, Front Neurosci †](https://doi.org/10.3389/fnins.2012.00149)
- **Outcome switching in trials.** In 102 trials, 62% had at least one primary outcome changed, introduced or omitted between protocol and publication, and 86% of surveyed trialists denied unreported outcomes existed — [Chan et al. 2004, JAMA †](https://doi.org/10.1001/jama.291.20.2457). COMPare audited 67 trials in top journals: most had discrepancies between pre-specified and reported outcomes, with hundreds of pre-specified outcomes unreported and hundreds of new outcomes silently added — [Goldacre et al. 2019, Trials †](https://doi.org/10.1186/s13063-019-3173-2)
- **Making flexibility visible instead of hidden.** Multiverse analysis reports results across all reasonable processing choices — [Steegen et al. 2016, Perspect Psychol Sci †](https://doi.org/10.1177/1745691616658637). Specification-curve analysis plots the estimate for every defensible specification — [Simonsohn, Simmons & Nelson 2020, Nat Hum Behav †](https://doi.org/10.1038/s41562-020-0912-z)
- **Blind analysis (physics).** Analysts finalise cuts, corrections and the analysis while the signal region or true values are hidden or offset, and "open the box" only once. This is standard in nuclear and particle physics — [Klein & Roodman 2005, Annu Rev Nucl Part Sci †](https://doi.org/10.1146/annurev.nucl.55.090704.151521). The authors argue for wider adoption (opinion) — [MacCoun & Perlmutter 2015, Nature †](https://doi.org/10.1038/526187a)
- **Preregistration.** Hypotheses and analysis plans are timestamped and frozen before data collection or access. The point is to make prediction distinguishable from postdiction, not to forbid exploration — [Nosek et al. 2018, PNAS †](https://doi.org/10.1073/pnas.1708274114)
- **Registered reports.** Peer review of the introduction, methods and analysis plan happens before data collection (Stage 1). If accepted, the journal grants "in-principle acceptance" and publishes regardless of outcome, provided the protocol is followed (Stage 2) — [Center for Open Science](https://www.cos.io/initiatives/registered-reports)
- **Effect on positive-result rates.** For the first hypothesis of each paper, standard psychology articles were positive 96% of the time (n=152) against 44% for registered reports (n=71, all published by November 2018). The gap was nearly as large when direct replications were excluded (96% vs 50%) — [Scheel, Schijen & Lakens 2021, AMPPS](https://doi.org/10.1177/25152459211007467). 61% of registered-report hypotheses were not supported — [Allen & Mehler 2019, PLOS Biol †](https://doi.org/10.1371/journal.pbio.3000246). 353 researchers rated registered reports higher on rigour and quality, in a design blind to format — [Soderberg et al. 2021, Nat Hum Behav](https://www.nature.com/articles/s41562-021-01142-4)
- **Preregistration adherence.** All 27 Psychological Science articles with a Preregistered badge (2015–2017) were checked. Only 2 had no deviations; 1 disclosed all its deviations, and 9 disclosed none. Undisclosed deviations concerned sample size, exclusion criteria and analysis — [Claesen et al. 2021, R Soc Open Sci](https://pmc.ncbi.nlm.nih.gov/articles/PMC8548785)

### Inferences
- What a tool would need to record so that the "when" of each choice is auditable:
  - an immutable, timestamped plan (hypotheses, primary outcome, N and stopping rule, exclusion rules, model specification);
  - an append-only log of each analysis run, with code version, parameters, the data subset touched, and whether outcome data were visible at the time;
  - the first time the outcome or labels were unblinded;
  - every deviation from the plan, linked to the step it changed;
  - every specification actually tried, not just the reported one.
- The Claesen result shows that a plan alone is not enough. Disclosure of deviations must be mechanical, as a diff between plan and executed analysis, rather than left to authors.
- "Analysis choices tried" is the information most absent from papers, and the most valuable to show. A multiverse or specification-curve view is a ready-made presentation pattern for a claim that depends on choices.
- Blind analysis in physics is a precedent for a tool-enforced unblinding step: a recorded, irreversible event after which further choices are labelled exploratory.

### Gaps
- Exact John et al. 2012 per-item percentages were not verified in this session. Commonly quoted figures are about 63% for not reporting all DVs and about 56% for collecting more data after looking at significance, but the condition and exact values need checking against Table 1.
- No study was found that measures whether tool-level provenance of choice timing reduces p-hacking. The design inference above is untested.
- COMPare exact counts (for example the number of trials with discrepancies) were not re-verified.

---

## 4. Negative and null results: how they are handled and lost (the file drawer)

### Takeaway
Null results are lost mostly before submission: authors decide not to write them up because they seem uninteresting. Journal rejection is a smaller factor. The published literature consequently shows positive rates of about 85–96%, against about 44–61% where publication is guaranteed in advance (registered reports). In clinical trials the gap is documented per drug, and the missing results are a matter of public record. Little evidence covers whether nulls are recorded at the bench even when they are not published.

### Cited Findings
- The "file drawer problem" names the concern that journals hold the 5% of studies showing Type I errors while file drawers hold the 95% showing non-significant results — [Rosenthal 1979, Psychol Bull †](https://doi.org/10.1037/0033-2909.86.3.638)
- **TESS (a known population of 221 NSF-funded survey experiments).** About 65% of null-result studies were never written up. Strong results were 40 percentage points more likely to be published, and 60 points more likely to be written up, than null results. Failure to publish relates most strongly to authors' perception that nulls are "uninteresting and not worthy of further analysis or publication", so the loss happens at the author's desk, not the editor's. Fanelli argues even this underestimates the problem — [Franco, Malhotra & Simonovits 2014, Science](https://pubmed.ncbi.nlm.nih.gov/25170047/); [Nature news](https://www.nature.com/articles/nature.2014.15787)
- Positive results across disciplines rose from about 70% in 1990 to about 86% in 2007, in 4,600 papers — [Fanelli 2012, Scientometrics †](https://doi.org/10.1007/s11192-011-0494-7)
- Positive-result rates were 96% in standard psychology papers against 44% in registered reports — [Scheel et al. 2021](https://doi.org/10.1177/25152459211007467)
- **Antidepressant trials registered with the FDA.** 37 of 38 positive trials were published. Of 36 negative or questionable trials, 22 were not published and 11 were published in a way that conveyed a positive outcome. The literature showed 94% positive against 51% per FDA review — [Turner et al. 2008, NEJM †](https://doi.org/10.1056/NEJMsa065779)
- Only 40.9% of trials covered by the US FDAAA reported results on ClinicalTrials.gov within the legally required 12 months — [DeVito, Bacon & Goldacre 2020, Lancet †](https://doi.org/10.1016/S0140-6736(19)33220-9)
- **Publishing replications (Baker survey).** 24% had published a successful replication and 13% a failed one. Only 12% reported being unable to publish a successful replication and 10% a failed one. Respondents who published failed replications said editors and reviewers asked them to "play down comparisons with the original study". When work does not reproduce, researchers "often assume there is a perfectly valid (and probably boring) reason" — [Baker 2016](https://www.nature.com/articles/533452a)
- Null original findings in cancer biology "replicated" on the majority of criteria twice as often as positive ones (80% vs 40%). A null is not uninformative — [Errington et al. 2021](https://pmc.ncbi.nlm.nih.gov/articles/PMC8651293/)
- About half of 791 articles in five journals wrongly read a non-significant result as "no effect" (commentary with a small audit; opinion piece signed by 800+ scientists) — [Amrhein, Greenland & McShane 2019, Nature †](https://doi.org/10.1038/d41586-019-00857-9)
- Registered reports remove the author-side disincentive: in-principle acceptance means the outcome cannot affect publication — [COS](https://www.cos.io/initiatives/registered-reports)

### Inferences
- The decisive filter is the author's decision to write up, so a tool that makes recording a null as cheap as recording a positive targets the right point in the pipeline. Examples: the same claim template with outcome "not supported", and checks that keep their history when they fail.
- Nulls need their own uncertainty display, an interval that shows which effect sizes are excluded. Otherwise they will be read as "no effect" (Amrhein) or as uninformative.
- Failed checks and abandoned branches should remain visible in a project's record, not deleted. This is the tool-level equivalent of keeping the file drawer open.

### Gaps
- No empirical study was found on whether negative results are recorded in lab notebooks or ELNs, as opposed to being published. The literature measures publication, not bench recording.
- No direct evidence was found on what makes an individual scientist record versus discard a failed run inside the lab. Franco's "perceived uninteresting" is the closest finding, and it concerns publication.

---

## 5. Uncertainty communication: how scientists and readers interpret error bars, intervals and "significant"

### Takeaway
Even published researchers misread error bars. Many do not distinguish SE from CI, believe that touching 95% CIs mean p≈0.05, and ignore whether data are paired. Most endorse false statements about what a CI means. A common error is to treat "significant versus not significant" as evidence of a difference. Visualisation research shows that bar charts with error bars bias readers, and that showing only inferential (mean) uncertainty makes effects look bigger than showing outcome variability. The ASA (2016) and the "new statistics" call for estimation, meaning effect sizes with intervals, over dichotomous significance.

### Cited Findings
- **Belia et al. 2005.** Researchers who had published in psychology, behavioural neuroscience and medical journals did a web task: move one mean until the error bars indicated p=.05. Many showed "severe misconceptions": they did not distinguish CIs from SE bars and did not consider whether the means were independent or repeated measures. According to a secondary summary, only about 35% were within 25% of the correct gap. The sample size of about 473 and the 35% figure come from secondary sources and memory (†) — [Belia et al. 2005, Psychol Methods 10:389](https://pubmed.ncbi.nlm.nih.gov/16392994/); [secondary summary](https://www.scienceblogs.com/cognitivedaily/2007/03/29/most-researchers-dont-understa)
- **Overlap rules.** 95% CIs that just touch correspond to p≈.006 for independent means, not .05. Overlap of about half an arm corresponds to p≈.05. SE bars that just touch correspond to p≈.16 — [Cumming & Finch 2005, Am Psychol "Inference by eye" †](https://doi.org/10.1037/0003-066X.60.2.170); [Cumming, Fidler & Vaux 2007 †](https://doi.org/10.1083/jcb.200611141)
- **CI misinterpretation.** On six false statements about a 95% CI, researchers and students alike endorsed more than three on average — [Hoekstra et al. 2014, Psychon Bull Rev](https://link.springer.com/article/10.3758%2Fs13423-013-0572-3)
- **Catalogue of misreadings.** 25 common misinterpretations of p-values, CIs and power are documented — [Greenland et al. 2016, Eur J Epidemiol †](https://doi.org/10.1007/s10654-016-0149-3)
- **"Difference in significance" error.** Of 513 neuroscience papers in top journals, 157 made a comparison where this error was possible. 79 used the incorrect procedure (one effect significant, the other not, therefore they differ) and 78 the correct one — [Nieuwenhuis, Forstmann & Wagenmakers 2011, Nat Neurosci †](https://doi.org/10.1038/nn.2886). "The difference between 'significant' and 'not significant' is not itself statistically significant" — [Gelman & Stern 2006, Am Stat †](https://doi.org/10.1198/000313006X152649)
- **ASA statement (2016), six principles** (†):
  1. p-values can indicate incompatibility of data with a specified model;
  2. they do not measure the probability that the hypothesis is true, or that the data arose by chance alone;
  3. conclusions should not rest only on a threshold;
  4. proper inference needs full reporting and transparency;
  5. p does not measure effect size or importance;
  6. by itself p is not a good measure of evidence.

  [Wasserstein & Lazar 2016, Am Stat](https://doi.org/10.1080/00031305.2016.1154108). A 2019 editorial (opinion) went further: "don't say 'statistically significant'", and "ATOM": Accept uncertainty; be Thoughtful, Open, Modest — [Wasserstein, Schirm & Lazar 2019 †](https://doi.org/10.1080/00031305.2019.1583913)
- **"New statistics."** Cumming recommends estimation over NHST: effect sizes, CIs and meta-analytic thinking, plus preregistration and full reporting, set out as 25 guidelines — [Cumming 2014, Psychol Sci †](https://doi.org/10.1177/0956797613504966)
- **Reader perception of charts.** Viewers judge values that fall inside a bar as more likely than equally distant values outside it (the within-the-bar bias) — [Newman & Scholl 2012, Psychon Bull Rev †](https://doi.org/10.3758/s13423-012-0247-5). Error bars are "considered harmful" for judging mean and error; gradient and violin encodings reduce the bias — [Correll & Gleicher 2014, IEEE TVCG †](https://doi.org/10.1109/TVCG.2014.2346298)
- Showing inferential uncertainty (95% CI of the mean) instead of predictive uncertainty (the spread of outcomes) leads readers to overestimate treatment effects and to pay more for a treatment — [Hofman, Goldstein & Hullman 2020, CHI †](https://doi.org/10.1145/3313831.3376454). Animated hypothetical outcome plots outperformed error bars and violin plots for judging the reliability of differences — [Hullman, Resnick & Adar 2015, PLOS ONE †](https://doi.org/10.1371/journal.pone.0142444)
- **Bar graphs hide distributions.** 85.6% of papers in top physiology journals (Q1 2014) had at least one bar graph of continuous data, mostly mean ± SE rather than SD. Many different distributions produce the same bar graph. The authors recommend scatter or dot plots, especially for small n — [Weissgerber et al. 2015, PLOS Biol](https://pmc.ncbi.nlm.nih.gov/articles/PMC4406565)

### Inferences
- An evidence view should label every error bar's type (SD, SE or CI and its level), its n and its unit inline, never only in a legend. Belia shows that even experts conflate these.
- For small-n wet-lab data, the individual points should be the default (Weissgerber), with summary intervals overlaid.
- When a claim compares two effects, the interface should show the CI of the difference, not two separate significance verdicts (Nieuwenhuis).
- "Significant" as a binary badge on a claim would reproduce the dichotomisation the ASA warns against. Better: show the estimate, the interval and the planned threshold, with the threshold labelled as a decision rule rather than a property of truth.
- Hofman et al. imply a choice that matters for showing "how big" an effect is: the interface should be able to show outcome variability (prediction interval) next to mean uncertainty (CI).

### Gaps
- The full text of Belia 2005 was not available. The N and the 35% figure are from secondary sources.
- Little research was found on how scientists, as opposed to lay readers, interpret uncertainty displays in software interfaces. Most visualisation studies use crowd workers.

---

## 6. Computational analysis: notebook reproducibility, hidden state, environment versions, random seeds

### Takeaway
Large-scale re-execution studies find that most shared research code does not run as published. About 24–26% of Jupyter notebooks run without error, about 4% reproduce their stored outputs, and 74% of Dataverse R scripts fail on first run. Studies of biomedical-paper notebooks find similarly low rates. The dominant causes are undeclared or mis-declared dependencies, hidden state and out-of-order execution, absolute or missing data paths, and missing narrative. Results can also differ across operating systems, library versions and random seeds even when code runs.

### Cited Findings

**Jupyter at scale**
- **Pimentel et al. 2019 (MSR), 1.4M GitHub notebooks.**
  - Of 863,878 attempted executions of notebooks with an unambiguous execution order, 24.11% ran without errors and 4.03% produced the same results as stored.
  - 36.36% had out-of-order cells and 76.90% had execution-counter skips, which indicate re-executed or deleted cells (possible hidden state). 21.11% had non-executed code cells.
  - Only 13.72% declared dependencies (requirements.txt, setup.py, Pipfile).
  - 29.23% of executions failed with ImportError or ModuleNotFoundError. Surprisingly, this rose to 45.18% for notebooks with declared dependencies, against 31.24% without, so dependency files were incomplete.
  - NameError accounted for 14.53% (linked to hidden state and order) and FileNotFoundError or IOError for 12.59% (absolute paths, data not in the repository).
  - Only 1.54% imported testing modules, and 30.93% had no markdown at all.
  - The authors recommend restarting and re-running top to bottom before committing, declaring dependencies, using relative paths and adding tests.

  [Pimentel et al. 2019](https://leomurta.github.io/papers/pimentel2019a.pdf)
- The extended study (Empirical Software Engineering 2021) notes the original may have underestimated reproducibility by using shared environments and a single execution order. A secondary report says alternative cell orders raised the rate from about 4.9% to 15%; this figure is not verified here — [Pimentel et al. 2021, EMSE](https://link.springer.com/10.1007/s10664-021-09961-9)
- **Rule, Tabard & Hollan 2018 (CHI), 1,227,573 GitHub notebooks (about 95% of those public in July 2017).**
  - 27.6% had no text at all, and the median text in the rest was 218 words.
  - 43.9% of notebooks with output had a non-linear execution order.
  - In 145 academic notebooks: 55% had an introductory text cell but only 3% a concluding one. Among those with non-header text, 88% described analytical steps, only 34% explained reasoning and 38% discussed results. Half of the commented notebooks used comments to switch off alternative code: forking paths kept in comments, not in records.

  The authors frame a tension between exploration and explanation — [Rule, Tabard & Hollan 2018](https://par.nsf.gov/servlets/purl/10064423)
- **Biomedical-publication notebooks.** In the 2022 preprint, of 9,625 notebooks linked to 1,419 PubMed-indexed papers, 396 ran without errors and 245 reproduced the original results. The published GigaScience version expanded the corpus to 27,271 notebooks (22,578 Python) from 3,467 articles and again found most could not be executed automatically — [Samuel & Mietchen, arXiv 2209.04308](https://arxiv.org/abs/2209.04308); [GigaScience 2024](https://doi.org/10.1093/gigascience/giad113)
- **R code on Harvard Dataverse.** 9,078 R files from 2,109 replication datasets (2010–2020) were run in a clean environment. 74% failed on first execution and 56% still failed after automatic code cleaning, with common errors including packages failing to load — [Trisovic et al. 2022, Sci Data](https://doi.org/10.1038/s41597-022-01143-6)
- The Pimentel no-error rate (24.11%) is close to the 24.9% buildability rate in a general study of computer-systems research artifacts — [Pimentel et al. 2019, citing Collberg & Proebsting](https://leomurta.github.io/papers/pimentel2019a.pdf)

**How analysts actually work (CHI and HCI studies)**
- Data scientists described exploratory notebooks as messy: they keep alternatives, re-run cells and clean up for sharing later, if ever — [Kery, Radensky, Arya, John & Myers 2018, CHI †](https://doi.org/10.1145/3173574.3173748)
- Code-gathering tools use program slicing to recover the minimal ordered code that produced a chosen output, addressing hidden state after the fact — [Head et al. 2019, CHI †](https://doi.org/10.1145/3290605.3300500)
- Nine pain points span the workflow from setup to deployment, including reproducing, reusing and archiving the history within and between notebooks. The study used interviews (n=20 per the abstract), field observation and a confirmation survey (n=156) — [Chattopadhyay et al. 2020, CHI](https://doi.org/10.1145/3313831.3376729)
- Pimentel et al. conclude that notebooks "may not be very suitable for tracking provenance by themselves" and recommend dedicated provenance tools, such as noWorkflow, which captures the execution provenance of Python scripts — [Pimentel et al. 2019](https://leomurta.github.io/papers/pimentel2019a.pdf); [noWorkflow](https://github.com/gems-uff/noworkflow)

**Environment, OS and numerical nondeterminism**
- Neuroimaging pipelines (FSL, FreeSurfer, CIVET) gave different results on different operating systems because of floating-point and system-library differences — [Glatard et al. 2015, Front Neuroinform †](https://doi.org/10.3389/fninf.2015.00012)
- FreeSurfer version and workstation or OS changes altered anatomical measurements — [Gronenschild et al. 2012, PLOS ONE †](https://doi.org/10.1371/journal.pone.0038234)
- A widely used Python script for NMR chemical-shift calculation gave different results on different operating systems, because file-listing order was not sorted — [Bhandari Neupane et al. 2019, Org Lett †](https://doi.org/10.1021/acs.orglett.9b03216)

**Random seeds and run-to-run variance**
- In deep reinforcement learning, two sets of 5 random seeds of the same algorithm and hyperparameters produced statistically different performance distributions. Reported gains can be seed artefacts — [Henderson et al. 2018, AAAI †](https://arxiv.org/abs/1709.06560)
- The NeurIPS 2019 reproducibility programme introduced an ML reproducibility checklist covering the number of runs and seeds, how results were aggregated (mean, error bars), hyperparameter ranges, compute infrastructure and code and data availability — [Pineau et al. 2021, JMLR †](https://jmlr.org/papers/v22/20-303.html)

**Forensic cases where computational errors hid in plain sight**
- In the Duke chemosensitivity signatures, re-analysis found off-by-one row offsets, reversed sensitive/resistant labels and other errors invisible in the papers. These were found only by reconstructing the analysis from the data — [Baggerly & Coombes 2009, Ann Appl Stat †](https://doi.org/10.1214/09-AOAS291)

### Inferences
- A computational "check passed" is only meaningful with the environment pinned: interpreter and library versions, OS, hardware where floating-point matters, seeds, and data hash. A claim view should show these as part of the evidence, and flag when a check ran in a different environment from the one that produced the claim.
- Hidden state is a property a tool can detect mechanically: execution order differing from document order, counter skips, cells edited after running. It can refuse to mark a result as reproducible until a clean top-to-bottom re-run from a fresh process has matched.
- Seeds should be treated as a replicate dimension, not a constant. A result that holds for one seed is n=1 on that axis, which mirrors the technical/biological replicate distinction in wet labs.
- Rule et al.'s 34% (reasoning) and 38% (results) suggest a recorded analysis rarely says why. A claims and checks structure that requires a stated purpose per check would fill exactly the missing narrative layer.

### Gaps
- The final GigaScience figures from Samuel & Mietchen (count of notebooks with identical results) were not retrieved. The preprint figures are given above.
- The figures from the Pimentel 2021 extended study were not verified.
- No study was found that quantifies how often seeds are reported in published computational science outside ML.

---

## 7. Analysis tools: how they present or hide the information needed for judgment

### Takeaway
The tools in common use (spreadsheets, statistics packages, plotting defaults, notebooks) tend to show the final number or figure and drop the context needed to judge it. They lose N and its unit, the distribution behind a summary, exclusions, the alternatives tried, execution order and environment, and sometimes silently corrupt data. The documented failures are concrete: gene names converted to dates, rows dropped from a spreadsheet range, bar charts that hide distributions, p-values inconsistent with their own test statistics, and image duplication.

### Cited Findings
- **Spreadsheet auto-conversion.** About 20% of papers with Excel gene lists in supplementary files (704 of 3,597) contained gene names corrupted into dates or numbers, for example SEPT2 or MARCH1 — [Ziemann, Eren & El-Osta 2016, Genome Biol †](https://doi.org/10.1186/s13059-016-1044-7)
- **Spreadsheet range error with policy impact.** In Reinhart and Rogoff's debt and growth analysis, a coding error excluded countries from an average. Together with selective data exclusion and unconventional weighting, it changed the headline result — [Herndon, Ash & Pollin 2014, Camb J Econ †](https://doi.org/10.1093/cje/bet075)
- **Default chart types hide distributions.** 85.6% of physiology papers used bar graphs for continuous data — [Weissgerber et al. 2015](https://pmc.ncbi.nlm.nih.gov/articles/PMC4406565). Bars also induce a within-the-bar perceptual bias — [Newman & Scholl 2012 †](https://doi.org/10.3758/s13423-012-0247-5)
- **Reported statistics inconsistent with themselves.** An automated check (statcheck) of 16,695 psychology papers found that about half of papers with NHST had at least one p-value inconsistent with its test statistic and degrees of freedom. About 1 in 8 had a gross inconsistency that could change the significance conclusion, more often in the direction of significance — [Nuijten et al. 2016, Behav Res Methods †](https://doi.org/10.3758/s13428-015-0664-2)
- **Image evidence.** 782 of 20,621 papers (3.8%) in 40 journals contained inappropriately duplicated images — [Bik, Casadevall & Fang 2016, mBio †](https://doi.org/10.1128/mBio.00809-16)
- **Notebooks hide execution history.** Hidden state, out-of-order execution and non-executed cells are pervasive, and alternatives are kept as commented-out code — [Pimentel et al. 2019](https://leomurta.github.io/papers/pimentel2019a.pdf); [Rule et al. 2018](https://par.nsf.gov/servlets/purl/10064423)
- **Analysis parameters missing from the record.** Many of 241 fMRI papers omitted key pipeline parameters — [Carp 2012 †](https://doi.org/10.1016/j.neuroimage.2012.07.004). In RP:CB, data for effect sizes were available for only 4 of 193 experiments — [Errington et al. 2021](https://elifesciences.org/articles/67995)
- **Forensic reconstruction needed.** Errors in the Duke signatures were invisible in the published outputs and required re-deriving results from raw data — [Baggerly & Coombes 2009 †](https://doi.org/10.1214/09-AOAS291)
- **Tool features that expose information.** Point-plot templates for small-n data — [Weissgerber et al. 2015](https://pmc.ncbi.nlm.nih.gov/articles/PMC4406565). Code-gathering from output back to the minimal code — [Head et al. 2019 †](https://doi.org/10.1145/3290605.3300500). Linting for notebook quality (Julynter) — [Pimentel et al. 2021](https://link.springer.com/10.1007/s10664-021-09961-9). Specification curves for the analysis space — [Simonsohn et al. 2020 †](https://doi.org/10.1038/s41562-020-0912-z)

### Inferences
- The information that tools typically drop maps one-to-one onto the checklist items in Section 1. A tool that preserves the link from each displayed number to its N and unit, distribution, exclusions, code and environment, and the time each choice was made, would make the checklist answerable by inspection instead of by asking the authors, which is RP:CB's main bottleneck.
- Statcheck shows that cheap internal-consistency checks find real problems at scale. A claims tool can run such checks continuously (test statistic, df and p agree; N in text matches N in data; figure values match source data). It should present them as consistency checks, not as evidence that the claim is true (see Section 8).
- Auto-conversion and silent range errors argue for raw data being immutable and hashed, with every transformation recorded.

### Gaps
- No systematic study was found comparing how different statistics packages (GraphPad Prism, SPSS, R, Python) present uncertainty and N by default, or how those defaults shape what gets reported.
- No large-scale evidence was found on electronic lab notebook (ELN) effects on reproducibility.

---

## 8. Verification versus validation: "the check passed" versus "the claim is true"

### Takeaway
Engineering and computational science have a precise vocabulary. Verification asks whether the model or code correctly implements its specification ("solving the equations right"). Validation asks whether the model represents reality adequately for an intended use, within a stated domain ("solving the right equations"). Philosophers of science add that for open natural systems, validation in the strong sense is impossible: agreement with observations confirms only partially, and finite tests cannot establish universal claims. The reproducibility literature adds a three-level split: methods reproducibility, results reproducibility and inferential reproducibility. Passing a check at one level says nothing about the next.

### Cited Findings
- **V&V definitions.** Verification is "the process of determining that a model implementation accurately represents the developer's conceptual description of the model and the solution to the model". Validation is "the process of determining the degree to which a model is an accurate representation of the real world from the perspective of the intended uses of the model" (AIAA 1998 definitions) — [Oberkampf & Trucano 2002, Prog Aerosp Sci †](https://doi.org/10.1016/S0376-0421(02)00005-2)
- **Validation is use-specific.** Validation and uncertainty quantification are tied to specific quantities of interest and to a domain of applicability. Predictions outside the validated domain carry uncertainty that validation does not cover — [National Research Council 2012, *Assessing the Reliability of Complex Models: VVUQ* †](https://doi.org/10.17226/13395)
- **Applicability domain.** The OECD principles for validating (Q)SAR models require (1) a defined endpoint, (2) an unambiguous algorithm, (3) a defined domain of applicability, (4) appropriate measures of goodness-of-fit, robustness and predictivity, and (5) a mechanistic interpretation if possible — [OECD 2007 guidance †](https://doi.org/10.1787/9789264085442-en)
- **Strong verification of models is impossible.** Verification and validation of numerical models of natural systems is impossible because natural systems are never closed and model results are always non-unique. Models can be confirmed by agreement between observation and prediction, but confirmation is inherently partial — [Oreskes, Shrader-Frechette & Belitz 1994, Science 263:641 †](https://doi.org/10.1126/science.263.5147.641)
- **Finite tests versus universal claims.** Popper's asymmetry: no finite number of agreeing observations verifies a universal statement, while a single well-established counterinstance can falsify it — [Stanford Encyclopedia of Philosophy, "Karl Popper" †](https://plato.stanford.edu/entries/popper/). The software analogue: "Program testing can be used to show the presence of bugs, but never to show their absence" — [Dijkstra, EWD249 (1970) †](https://www.cs.utexas.edu/~EWD/ewd02xx/EWD249.PDF)
- **Severe testing.** Data provide good evidence for a claim only if the test would very probably have failed had the claim been false. A check the claim would pass regardless is no evidence — [Mayo 2018, *Statistical Inference as Severe Testing* †](https://doi.org/10.1017/9781107286184)
- **Three levels of reproducibility.** Methods reproducibility means the same data and procedures give the same results. Results reproducibility means a new study gives corroborating results. Inferential reproducibility means the same conclusions are drawn from a replication or re-analysis — [Goodman, Fanelli & Ioannidis 2016, Sci Transl Med †](https://doi.org/10.1126/scitranslmed.aaf5027). NASEM uses "reproducibility" for the same data and code giving the same results, and "replicability" for new data giving consistent results — [NASEM 2019, *Reproducibility and Replicability in Science* †](https://doi.org/10.17226/25303)
- **The verdict depends on the criterion.** The same 97 cancer-biology effects "replicated" at rates from 18% to 79% depending on the criterion — [Errington et al. 2021](https://pmc.ncbi.nlm.nih.gov/articles/PMC8651293/)
- **Re-running is not confirming.** Fewer than 31% of researchers think a failed reproduction means the original is probably wrong — [Baker 2016](https://www.nature.com/articles/533452a). Conversely, notebooks that re-run without error (24%) mostly do not reproduce their outputs (4%) — [Pimentel et al. 2019](https://leomurta.github.io/papers/pimentel2019a.pdf)
- **The test-oracle problem.** Scientific software often lacks test oracles, because the correct output is unknown, which is why the software was written. Testing therefore relies on partial oracles, metamorphic relations, analytical special cases and comparison with other implementations — [Kanewala & Bieman 2014, Inf Softw Technol †](https://doi.org/10.1016/j.infsof.2014.05.006)
- **Models as approximations.** "Since all models are wrong the scientist cannot obtain a 'correct' one by excessive elaboration" — [Box 1976, JASA †](https://doi.org/10.1080/01621459.1976.10480949)
- **Absence of evidence.** Reading non-significance as absence of an effect is a claim-level error that a passed "no difference" check invites — [Amrhein et al. 2019 (opinion) †](https://doi.org/10.1038/d41586-019-00857-9); [Makin & Orban de Xivry 2019 †](https://elifesciences.org/articles/48175)

### Inferences
- A claims, checks and evidence interface should type every check by what it can establish:
  - verification (code or calculation matches specification);
  - internal consistency (numbers agree with each other);
  - methods reproducibility (re-run gives the same output);
  - results replication (new data agree);
  - validation for a stated domain.

  Each type should carry a fixed explanation of what passing does not show.
- A claim should state its scope (population, conditions, parameter range, validated domain). Checks should be displayed relative to that scope, for example "passed on n=3 biological replicates of cell line X at 37°C", so a finite-sample pass is never rendered as a universal "true".
- Mayo's severity criterion suggests a per-check field: "would this check have failed if the claim were false?" Checks that cannot fail (for example a re-run of deterministic code, or a test written after seeing the output) should be visually weaker than discriminating ones.
- Replication verdicts should display the criterion used (Errington's spread from 18% to 79%).

### Gaps
- No empirical study was found of how working scientists themselves verbalise the difference between "check passed" and "claim true" in practice. The distinction is well defined in engineering V&V and philosophy, but its use at the bench is undocumented in the sources found.
- Domain-of-validity reporting practices in computational papers outside engineering V&V and QSAR were not surveyed.
