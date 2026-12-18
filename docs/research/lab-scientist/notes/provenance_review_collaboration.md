# Provenance, internal review, collaboration and handoff in research groups

Scope: how research groups track provenance, review each other's work, correct errors and hand results on, and what they lack when they pick up someone else's work. These notes feed the interface design of a desktop research tool that keeps claims, evidence, checks, review decisions and revision history.

Labels used below:
- **[A]**: academic lab practice.
- **[R]**: regulated (GxP: GLP, GMP, GCP) practice.
- **[C]**: a classic source from before 2015.
- **[UV]**: taken from prior knowledge with a DOI or official URL, not re-fetched in this session. Check the exact figures or wording before quoting.

Everything else was checked against search results or fetched pages in this session.

---

## 1. Provenance standards and tools: what they record, whether scientists look at it, and how it is shown

### Takeaway
Standards (W3C PROV, RO-Crate, Workflow Run RO-Crate, CWLProv) and tools (Galaxy, Nextflow, Snakemake, DataLad, DVC) record execution provenance well: what ran on which inputs, with which parameters and code, by which agent, producing which outputs. Almost none of them record why a step was taken (rationale) or whether a result was checked and by whom (review state). Evidence on when scientists actually consult provenance is thin and mostly qualitative: deciding whether to trust and reuse data, debugging and re-running, and, in regulated labs only, mandatory audit-trail review. The one solid visualisation study (Borkin et al. 2013) favours grouped, time-ordered layouts over raw node-link graphs.

### Cited Findings
**Standards**
- W3C PROV-DM (2013 W3C Recommendation family) has three core types: **Entity**, **Activity** and **Agent**.
  - Its relations are `used`, `wasGeneratedBy`, `wasDerivedFrom` (with subtypes `wasRevisionOf`, `wasQuotedFrom`, `hadPrimarySource`), `wasAttributedTo`, `wasAssociatedWith` (optionally with a **Plan**), `actedOnBehalfOf` and `wasInformedBy`.
  - **Bundles** let provenance itself carry provenance.
  - Sources: [W3C PROV-DM](https://www.w3.org/TR/prov-dm/); [PROV Overview](https://www.w3.org/TR/prov-overview/) [UV].
- Herschel, Diestelkämper and Ben Lahmar (2017, *VLDB Journal*), "A survey on provenance: What for? What form? What from?":
  - It classifies provenance into four types: provenance metadata, information-system provenance, workflow provenance and data provenance.
  - The detailed discussion centres on workflow and data provenance.
  - Listed uses include assessing quality, preserving processes for repeatability and supporting query or process development.
  - Sources: [Springer](https://link.springer.com/article/10.1007%2Fs00778-017-0486-1); [author PDF](https://www.ipvs.uni-stuttgart.de/departments/de/resources/papers/provenance_survey_online.pdf).
- RO-Crate packages research data together with a JSON-LD metadata file (`ro-crate-metadata.json`) built on schema.org. Source: [Soiland-Reyes et al. 2022, *Data Science*](https://doi.org/10.3233/DS-210053) [UV].
- Workflow Run RO-Crate (Leo et al., *PLOS ONE*, Sept 2024; arXiv Dec 2023):
  - It defines three profiles of increasing detail:
    - **Process Run Crate**: one tool or process was run.
    - **Workflow Run Crate**: a whole workflow run.
    - **Provenance Run Crate**: adds step-level internal detail.
  - It is implemented in six workflow systems.
  - The motivation: earlier provenance models "lacked interoperable adoption across workflow management systems".
  - Sources: [PMC11386446](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC11386446/); [profile collection](https://www.researchobject.org/workflow-run-crate/profiles/).
- CWLProv: running `cwltool --provenance` produces a research object that holds the PROV record of a CWL run. Source: [Khan et al. 2019, *GigaScience*](https://doi.org/10.1093/gigascience/giz095) [UV].

**Workflow and versioning tools**
- Nextflow data lineage (Nextflow 25.04 onward; documented as experimental):
  - It records `WorkflowRun`, `TaskRun` and `FileOutput` records. Each has a hash-based lineage ID (`lid://`).
  - The `nextflow lineage` command has the subcommands `list`, `view`, `find`, `diff`, `check` (validates an output's checksum) and `render` (writes an HTML lineage graph).
  - Every run, including a resumed run, gets its own `WorkflowRun` record.
  - The `nf-prov` plugin exports BioCompute Object and RO-Crate.
  - Sources: [Nextflow docs](https://nextflow.io/docs/latest/data-lineage.html); [CLI reference](https://docs.seqera.io/nextflow/reference/cli/lineage); [nf-prov](https://registry.nextflow.io/plugins/nf-prov).
- DataLad: `datalad run` writes a machine-readable record of the command, its inputs and its outputs into the Git commit, and `datalad rerun` re-executes from that record. Source: [Halchenko et al. 2021, *JOSS*](https://doi.org/10.21105/joss.03262) [UV].
- DVC: `dvc.lock` stores content hashes of each stage's dependencies and outputs, plus its parameter values. `dvc status` lists the stages whose inputs changed. Sources: [dvc.yaml/dvc.lock docs](https://dvc.org/doc/user-guide/project-structure/dvcyaml-files); [dvc status](https://dvc.org/doc/command-reference/status) [UV].
- Snakemake produces self-contained HTML reports that link each result to the rule, code and parameters that produced it. Source: [Mölder et al. 2021, *F1000Research*](https://doi.org/10.12688/f1000research.29032.2) [UV].
- Galaxy histories record each tool, its version, its parameters and its inputs for every step. Source: [Galaxy Community 2024, *NAR*](https://doi.org/10.1093/nar/gkae410) [UV].
- Ragan et al. 2016 framework from visual analytics:
  - **Provenance types**: data, visualisation, interaction, **insight** and **rationale**.
  - **Purposes**: recall, replication, action recovery, collaborative communication, presentation and meta-analysis.
  - Source: [Ragan, Endert, Sanyal, Chen 2016, *IEEE TVCG*](https://doi.org/10.1109/TVCG.2015.2467551) [UV].

**Do scientists look at provenance, and when?**
- **Trust and reuse.** A qualitative end-user study [C, 2011] found that provenance helps end users judge whether data can be trusted and builds their confidence to reuse it. It works best alongside data-quality information, the data itself and the author's reputation. Source: [Provenance, End-User Trust and Reuse (Indiana U.)](https://scholarworks.iu.edu/dspace/items/44578406-d65f-43e7-9bc7-1a71bf6e8031/full).
- **Process information.** An interview study of archaeologists (about 10 participants) found needs for four kinds of process information ("paradata"): scope, provenance (origins of data), methods, and knowledge organisation and representation. Source: [Information needs on research data creation, ISIC 2022](https://informationr.net/ir/27-SpIssue/isic22/isic2208.html).
- **Documentation and reputation.** In data-reuse interviews with quantitative social scientists, the quality of documentation and the reputation of the data publisher build trust. Source: [IJDC article](https://ijdc.net/index.php/ijdc/article/download/11.1.96/427/1841). I matched this claim to the article from a search summary and did not read the full text.
- **[R] Review and audit.** In regulated labs, audit-trail review is a required part of record review (see section 2). Provenance is read routinely before approval and during inspection.
- **Debugging.** Nextflow's `lineage diff` and `check` exist for comparing runs and validating outputs. This is design intent, not evidence of how often they are used. Source: [Nextflow docs](https://nextflow.io/docs/latest/data-lineage.html).

**How provenance is visualised, and what works**
- Borkin et al. 2013 (*IEEE TVCG* 19(12)) compared **InProv** (a radial layout with time-based hierarchical grouping) against **Orbiter** (a conventional node-link graph). Participants were provenance experts, IT professionals and computational scientists.
  - InProv gave **higher accuracy** in identifying system activity on large, complex datasets.
  - The **time-based hierarchical grouping improved performance in both tools**.
  - InProv was rated as needing less mental and physical effort and as less stressful.
  - It was tested on graphs of up to 60,000 nodes.
  - With Orbiter, women's accuracy was 56% against men's 70%; with InProv the two were comparable.
  - Source: [Borkin et al. 2013 PDF](https://iis.seas.harvard.edu/papers/borkin13inprov.pdf).
- Probe-It! [C, around 2007–2008], a study on map quality:
  - Only a small share of scientists could identify imperfections in maps without knowledge provenance.
  - Most could identify them with provenance visualisation.
  - Sources: [Springer chapter](https://link.springer.com/chapter/10.1007/978-3-540-76856-2_72); [UTEP user-study report](https://scholarworks.utep.edu/cgi/viewcontent.cgi?article=1182&context=cs_techrep).
- AVOCADO (Stitz et al. 2016, biomedical) derived the tasks a provenance graph view must support from a graph-visualisation task taxonomy, and aggregates workflow-derived provenance. It reports no user study of its own. Source: [bioRxiv](https://www.biorxiv.org/content/10.1101/044164.full.pdf).
- A 2025 study with 18 researchers from an ocean research institute found that participants perceived a provenance tool as useful and easy to use, in both an immersive dome and on desktop monitors. Source: [arXiv 2507.18622](https://arxiv.org/pdf/2507.18622).

### Inferences
- Recording execution provenance is now routine: workflow managers, DataLad and DVC all do it. The layers missing for a claims-and-evidence tool are Ragan's **insight** and **rationale** types, and the **review state** (who checked it, against what, with what outcome). PROV can express review through `wasAttributedTo`, `actedOnBehalfOf` and Plans, but no surveyed tool shows it.
- PROV and RO-Crate fit as **import and export formats**, not as the user-facing model. The Workflow Run Crate profiles show a useful idea: graded granularity, from "a process ran" up to "full step-level detail". This argues for collapsible detail levels in the user interface.
- The visualisation evidence, which is limited, favours **aggregation and time-ordering** over raw node-link graphs. Grouping helped even the node-link tool. That supports a timeline or grouped-lineage view as the default, with a full graph only on demand.
- "When do scientists look at provenance?": the sources point to decision moments (should I trust or reuse this, why does this differ, can it be approved), not continuous browsing. Provenance should therefore surface **at the decision point**, next to the claim or the approval action.

### Gaps
- I found no quantitative study of how often academic scientists actually open provenance records, or at which project stage.
- I found no head-to-head evaluation of graph against list against timeline views for scientific provenance, apart from Borkin et al. (2013) and the older Probe-It! work. More recent studies (EuroVis/VIS provenance-visualisation surveys) were not reached in this session.
- I did not verify the exact granularity levels of CWLProv, or Galaxy's RO-Crate export details.

---

## 2. Internal review: how results are checked before they are trusted or published

### Takeaway
In **regulated labs [R]**, review is codified:
- A second person reviews and signs the original records.
- Electronic signatures must state their meaning (review, approval, responsibility, authorship).
- Audit trails are reviewed with the data, at the same frequency as the data.
- Corrections must keep the original visible and state a reason.

In **academic labs [A]**, review is informal and relies on the PI. Institutional guidance asks PIs to look at raw data and bring primary data to lab meetings, but misconduct-case analyses show most mentors had not done so. Exemplary labs rely on regular meetings and on cross-checking.

### Cited Findings
**Academic [A]**
- NIH Intramural guidelines say PIs and supervisors "should make a point to review experimental data frequently", and that figures presented in group meetings "should be accompanied by primary data for verification whenever possible." Source: [NIH OIR guidelines (PDF)](https://oir.nih.gov/system/files/media/file/2026-09/guidelines-conduct_research.pdf).
- MIT guidance says PIs should have an established practice of reviewing and discussing **primary (raw) data**, in addition to data prepared for meetings or publication. Source: [MIT Research Integrity best practices](https://research.mit.edu/security-integrity-and-compliance/research-integrity/best-practices-promoting-research-integrity).
- The US Office of Research Integrity says regular review of raw data "can catch both honest errors and intentional manipulations". Source: [ORI blog](https://ori.hhs.gov/blog/new-infographic-5-ways-supervisors-can-promote-research-integrity).
- Notebook sign-off: guidance has supervisors review and sign notebooks to attest that they are complete and accurate (Columbia best practices, as cited by a Penn State course). The same course cites Pascal (2006) on **collective review of data by the whole group** as a teaching tool. Source: [Penn State, Ethics of Data Management 2.3](https://sites.psu.edu/ethicsofdatamanagement/unit-2-generating-data/2-3-lab-notebook/).
- Observed practice (Antes, Kuykendall and DuBois 2019, *PLOS ONE*): in a qualitative study of "research exemplar" PIs, **regular team meetings** were the most-cited practice, discussed by **83%** and called "the cornerstone of rigorous research". Exemplars also showed scepticism towards raw data and cross-checked findings. Source: [PLOS ONE e0214595](https://journals.plos.org/plosone/article/file?id=10.1371%2Fjournal.pone.0214595&type=printable).
- **Failure of review in misconduct cases** (Wright, Titus and Cornelison 2008, closed ORI cases, around 45 cases from 1990–2004): about **73% of mentors had not reviewed raw or source data**. Secondary sources give 73% or 72%, so treat the exact figure cautiously. Sources: [Penn State course](https://sites.psu.edu/ethicsofdatamanagement/unit-2-generating-data/2-3-lab-notebook/); [VLIR Mind the GAP](https://mindthegap.vlir.be/course_category/supervision-and-mentoring/); original: [Wright et al. 2008, *Sci Eng Ethics*](https://doi.org/10.1007/s11948-008-9074-5) [UV].
- Quality management systems adapted for academic labs exist (for example the EQIPD quality system for preclinical research). They are proposals and pilots, not common practice. Sources: [Dirnagl et al. 2018, *EMBO Reports*](https://doi.org/10.15252/embr.201847143); [Bespalov et al. 2021, *eLife*](https://doi.org/10.7554/eLife.63294) [UV].
- **Witnessing:** the US moved to first-inventor-to-file (America Invents Act, effective 16 March 2013). This reduced the legal role of witnessed notebook pages ("read and understood by") in disputes over who invented first. Source: [USPTO AIA](https://www.uspto.gov/patents/laws/america-invents-act-aia) [UV].

**Regulated [R]**
- 21 CFR 211.194(a)(8) (GMP laboratory records) requires the initials or signature of **a second person** showing that the original records were reviewed for accuracy, completeness and compliance with established standards. This is the US legal basis of the "four-eyes" or "reviewed by" field. Source: [eCFR 211.194](https://www.ecfr.gov/current/title-21/chapter-I/subchapter-C/part-211/subpart-J/section-211.194) [UV wording].
- 21 CFR 11.50: a signed electronic record must show the printed name of the signer, the date and time, and the **meaning** of the signature (such as review, approval, responsibility or authorship). Source: [eCFR 11.50](https://www.ecfr.gov/current/title-21/chapter-I/subchapter-A/part-11/subpart-C/section-11.50) [UV wording].
- 21 CFR 58.130(e) (GLP): a change to an entry must not obscure the original, must state the **reason** for the change, and must be dated and identified when it is made. Source: [eCFR 58.130](https://www.ecfr.gov/current/title-21/chapter-I/subchapter-A/part-58/subpart-J/section-58.130) [UV wording].
- FDA, *Data Integrity and Compliance With Drug CGMP: Q&A* (final, Dec 2018; 18 questions and answers; draft April 2016):
  - Where a regulation sets when data must be reviewed (for example, before batch release), the audit trails for that data are reviewed at the same frequency. Otherwise the approach is risk-based.
  - The 2016 draft said audit trails for critical data should be reviewed **with each record and before final approval**. I did not confirm that wording in the final text.
  - Commentary says the audit trail should be reviewed by the person responsible for reviewing the record.
  - Sources: [FDA guidance page](https://www.fda.gov/regulatory-information/search-fda-guidance-documents/data-integrity-and-compliance-drug-cgmp-questions-and-answers-guidance-industry); [Sidley summary](https://sidley.com/ja/insights/newsupdates/2018/12/us-fda-issues-final-guidance-in-response-to-continued-lapses); [Duane Morris on the 2016 draft](https://www.duanemorris.com/alerts/fda_issues_draft_guidance_data_integrity_and_compliance_with_CGMP_0516.html); [Bioprocess Online](https://www.bioprocessonline.com/doc/fda-s-new-data-integrity-guidance-highlights-observations-0001).
- MHRA *GXP Data Integrity Guidance and Definitions* (March 2018):
  - For GCP, the need for audit-trail review is set by a risk assessment made before the trial.
  - Where second-person recording is used, it must be **contemporaneous** with the task, and the record must identify **both the person performing the task and the person completing the record**.
  - Sources: [MHRA Inspectorate blog (GCP)](https://mhrainspectorate.blog.gov.uk/2019/03/06/mhra-gxp-data-integrity-guidance-part-1-a-gcp-perspective); [MHRA guidance PDF](https://assets.publishing.service.gov.uk/government/uploads/system/uploads/attachment_data/file/687246/MHRA_GxP_data_integrity_guide_March_edited_Final.pdf).
- For UK GLP, the OECD *Advisory Document on Data Integrity* (20 Sept 2021) takes precedence over the MHRA guidance, which still supplements it. Source: [GOV.UK guidance page](https://www.gov.uk/government/publications/guidance-on-gxp-data-integrity).

**What gets reviewed**
- **[R]** Original records (raw data), metadata and the audit trail are reviewed together, before approval or release. Sources: [FDA 2018 Q&A](https://www.fda.gov/regulatory-information/search-fda-guidance-documents/data-integrity-and-compliance-drug-cgmp-questions-and-answers-guidance-industry); [eCFR 211.194](https://www.ecfr.gov/current/title-21/chapter-I/subchapter-C/part-211/subpart-J/section-211.194).
- **[A]** Guidance targets raw data. The NIH wording itself implies that lab meetings often show processed figures without the primary data. Interpretation is reviewed mainly in meetings and through external peer review. Sources: [NIH OIR](https://oir.nih.gov/system/files/media/file/2026-09/guidelines-conduct_research.pdf); [MIT](https://research.mit.edu/security-integrity-and-compliance/research-integrity/best-practices-promoting-research-integrity).

### Inferences
- GxP practice gives a ready model for review records:
  - an explicit reviewer separate from the author;
  - a **typed signature meaning** (reviewed, approved, authored, responsible);
  - a timestamp;
  - review scoped to a record together with its audit trail;
  - corrections that keep the original and carry a reason.

  An academic tool can borrow this structure without the regulatory burden.
- Academic review fails mainly through **absence**: no one looked at the raw data. It rarely fails through a bad review. A tool that makes "raw data not yet reviewed by a second person" visible on a claim addresses the documented failure mode directly.
- "What was reviewed" should be explicit, separating **raw data, analysis and interpretation**. These are distinct review targets in both settings, and one approval should not silently cover all three.

### Gaps
- I found no quantitative data on how often PIs in ordinary (non-misconduct) academic labs review raw data, or how lab-meeting review is recorded (minutes, slides, nothing).
- I found no studies on how **disagreements** within a lab are recorded. GxP has out-of-specification and deviation procedures, but I did not verify their sources in this session.
- I found no data on how common notebook witnessing remains after 2013, or on electronic-signature practice in academic electronic lab notebooks (ELNs).
- I did not verify EU GMP Annex 11 or PIC/S PI 041 wording on audit-trail review.

---

## 3. Corrections and retractions: how errors are found and whether corrections reach dependent work

### Takeaway
Corrections propagate poorly:
- About **95% of post-retraction citations in biomedicine do not acknowledge the retraction**.
- Retracted trials keep shaping systematic reviews and guidelines.
- Database flags lag behind.

Errors in shared methods, software or reagents (fMRI cluster inference, the Willoughby–Hoye scripts, misidentified cell lines) affect a **fuzzy, hard-to-enumerate set** of dependent studies. Even the size of that set gets disputed and corrected.

### Cited Findings
- Fang, Steen and Casadevall 2012 (*PNAS*), 2,047 retracted biomedical and life-science articles:
  - **67.4%** were attributable to misconduct: fraud or suspected fraud 43.4%, duplicate publication 14.2%, plagiarism 9.8%.
  - **21.3%** were attributable to error.
  - Source: [PNAS](https://doi.org/10.1073/pnas.1212247109) [UV].
- More than 10,000 papers were retracted in 2023, a record, mostly Hindawi special issues. Source: [Van Noorden 2023, *Nature*](https://doi.org/10.1038/d41586-023-03974-8) [UV].
- Hsiao and Schneider 2021 (*Quantitative Science Studies*):
  - The sample was 7,813 retracted PubMed papers, 169,434 citations and 48,134 citation contexts.
  - Of 13,252 **post-retraction** citation contexts, only **722 (5.4%)** acknowledged the retraction.
  - Retraction "did not change the way the retracted papers were cited".
  - Sources: [PMC9520488](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC9520488/); [dataset](https://databank.illinois.edu/datasets/IDB-3213475).
- In a follow-up analysis, **84.27% (2,660 of 3,156)** of post-retraction citation contexts did not acknowledge the retraction **and** expressed positive sentiment. Source: [Zenodo record](https://zenodo.org/records/8370893).
- [C] A 1999 study of 235 retracted articles found that fewer than 8% of later citations acknowledged the retraction. Source: as reported in [Hsiao and Schneider 2021](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC9520488/).
- Bar-Ilan and Halevi 2017 is a case study of post-retraction citations in context. I did not extract figures from it. Source: [PMC5629243](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC5629243/).
- Avenell et al. 2019 (*BMJ Open*) studied 12 retracted hip-fracture trials from one research group:
  - They were cited in **1,158** publications; **68** of these were systematic reviews, meta-analyses, other reviews, guidelines or trials.
  - **13** would likely change their findings if the trials were removed, and **8** more were unclear.
  - By July 2019 only **7 of the 12 (58%)** were marked as retracted in both Ovid MEDLINE and PubMed.
  - Source: [PMC6830710](https://pmc.ncbi.nlm.nih.gov/articles/PMC6830710).
- VITALITY Study I (2025, *BMJ*) identified **1,330** retracted trials and **847** systematic reviews that quantitatively synthesised them. Evidence from **68** systematic reviews with distorted conclusions was used in **157 guideline documents**. Source: [BMJ 2025 (White Rose eprint)](https://eprints.whiterose.ac.uk/id/eprint/226007/1/bmj-2024-082068.full.pdf).
- Among systematic reviews and guidelines citing retracted RCTs, **67%** did not mention the retracted status (2023 study, attributed in search results to Kataoka et al.). Source: [Systematic Reviews 2023](https://systematicreviewsjournal.Biomedcentral.com/counter/pdf/10.1186/s13643-023-02316-z.pdf).
- **Shared-software error: fMRI "cluster failure"** (Eklund, Nichols and Knutsson 2016, *PNAS*):
  - Parametric cluster inference in SPM, FSL and AFNI gave false-positive rates **up to 70%** against a nominal 5%.
  - A later **correction** replaced "some 40,000 fMRI studies" with "a number of fMRI studies".
  - Nichols later estimated that about 10% of the roughly 40,000 studies were at high risk.
  - The scope of affected work was itself corrected after publication.
  - Sources: [PMC4948312](https://pmc.ncbi.nlm.nih.gov/articles/PMC4948312); [Discover, "Cluster Failure revisited"](https://www.discovermagazine.com/cluster-failure-fmri-false-positives-revisited-9122); [Gelman blog discussion](https://statmodeling.stat.columbia.edu/2016/12/10/fmri-clusterf/).
- **Shared-script error: Willoughby–Hoye NMR scripts** (2014 *Nature Protocols*):
  - A 2019 natural-product paper (leptazolines A–D) found that calculated NMR shifts depended on the operating system, because file sorting differed.
  - Results were wrong on Ubuntu 16 and on one macOS version.
  - The scripts were amended to sort files correctly and to warn users. The RRID registry entry now carries a warning that points to the 2019 paper (PMID 31591889).
  - Sources: [PMC6919963](https://pmc.ncbi.nlm.nih.gov/articles/PMC6919963); [ChemistryViews](https://chemistryviews.org/?p=33776); [RRID SCR_017562](https://rrid.site/data/record/nlx_144509-1/SCR_017562/resolver?q=%2A); [Hoye lab addendum](https://hoye.chem.umn.edu/content/addendum-guide-small-molecule-structure-assignment-through-computation-%C2%B9h-and-%C2%B9%C2%B3c-nmr).
- **Shared-reagent error: misidentified cell lines** (Horbach and Halffman 2017, *PLOS ONE*):
  - **32,755** articles report research on misidentified cell lines, and these are cited by an estimated **about 500,000** papers.
  - The contamination of the literature "is not decreasing over time".
  - The ICLAC register listed **576** misidentified lines by June 2021, **531** with no known authentic stock.
  - Sources: [PubMed 29023500](https://pubmed.ncbi.nlm.nih.gov/29023500/); [EMBO J 2022](https://link.springer.com/article/10.15252/embj.2022111307).
- [C] **Citation distortion** (Greenberg 2009, *BMJ*): a citation network of 242 papers and 675 citations around one claim (β-amyloid in inclusion body myositis) showed citation bias, amplification and "invention" creating "unfounded authority". Source: [BMJ](https://doi.org/10.1136/bmj.b2680) [UV].

### Inferences
- The dominant failure is that **status does not travel along dependency links**. Citing authors do not see the retraction, and databases flag it late. A tool that stores explicit claim→evidence→source dependencies can push "upstream retracted, corrected or under question" onto dependent claims. That is exactly what bibliographic infrastructure fails to do.
- Errors in shared methods, software or reagents need a **"possibly affected"** state, not a binary valid/invalid flag. The scope is uncertain at first and is revised later (Eklund's 40,000 became "a number of").
- Errors are found mostly by **later, independent users of the same artefact**: a different operating system, a different group re-using the method, cell-line authentication. They are rarely found by the original review. A tool should make it cheap to record "used a different environment or source and got a different result" against an artefact.

### Gaps
- I found no data on how corrections propagate **inside** a lab, for unpublished claims and internal reports.
- I did not verify the current size of the Retraction Watch database, or the details of its 2023 transfer to Crossref.
- I did not verify average time-to-retraction figures (Steen et al. 2013 is the usual source) in this session.

---

## 4. Handoff and onboarding: knowledge loss when people leave and what newcomers need

### Takeaway
Evidence on knowledge loss at departure is consistent but mostly **small and qualitative**:
- PIs cannot find data after students leave.
- Students leave with the only copies.
- Half of one sample of master's students could not even reach their own data.

Larger quantitative signals come from adjacent measures: data availability decays about 17% per year, about 4% of public notebooks reproduce, and more than 70% of researchers report failing to reproduce others' work. Rationale and dead ends are kept informally (commented-out code, copied cells), so they are the first things lost. Tacit skill often transfers only in person.

### Cited Findings
- **[A] Faculty interviews (bioengineering and biomedical):** many researchers said data is hard to track down after students leave or graduate. One PI said they lack a full grasp of where everything is each time a student departs. Source: [Exploring Data Management Support Needs of Bioengineering and Biomedical Research Faculty](https://www.academia.edu/120217740/Exploring_Data_Management_Support_Needs_of_Bioengineering_and_Biomedical_Research_Faculty).
- **[A] University of Toronto (engineering):** one researcher said the lab had lost most of the data students collected. Students were expected to transfer their data when they finished. Source: [UofT paper](https://utoronto.scholaris.ca/server/api/core/bitstreams/c603213f-c174-4964-bd81-36a061a76c24/content).
- **[A] Master's students:** 8 of 16 interviewees (half) no longer knew how to access their own data. Source: [*Data Science Journal* 2020](https://datascience.codata.org/articles/10.5334/dsj-2020-030).
- **[A] Oregon State case study:** graduate students are often responsible for backups and often leave the institution with the data they collected. Source: [OSU](https://ir.library.oregonstate.edu/downloads/s7526f29r).
- **[A] Social-science graduate students** are expected to handle all data management on their own, and faculty "expect students to learn as they go". Source: [PMC9949669](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC9949669/).
- Vines et al. 2014 (*Current Biology*): across 516 studies aged 2–22 years, the **odds of the data still existing fell about 17% per year**, and the odds of a working author email fell about 7% per year. Source: [Current Biology](https://doi.org/10.1016/j.cub.2013.11.014) [UV].
- Baker 2016 (*Nature* survey of 1,576 researchers): **more than 70%** had failed to reproduce another scientist's experiment, and **more than 50%** had failed to reproduce their own. Source: [Nature 533:452](https://doi.org/10.1038/533452a) [UV].
- Pimentel et al. (MSR 2019; *Empirical Software Engineering* 2021):
  - They analysed 1.4M GitHub notebooks and attempted to execute 863,878 valid ones.
  - About **24%** ran without errors and about **4%** reproduced the same results. These two figures are from prior knowledge and the search did not confirm them.
  - The follow-up study raised reproducibility from **4.90% to 15.04%** by trying other cell orders.
  - Sources: [MSR 2019 PDF](https://leomurta.github.io/papers/pimentel2019a.pdf); [EMSE 2021](https://link.springer.com/10.1007/s10664-021-09961-9).
- Kery et al. (CHI 2018, 21 data scientists interviewed):
  - Alternatives and history are kept by **informal workarounds**: copying code, keeping unused cells, commenting code out.
  - Users must hold "a strong mental map" to tell versions apart, which leads to errors.
  - Formal versioning reduced clarity.
  - The search summary may have merged this with Kery's Variolite paper (CHI 2017).
  - Source: [ACM DL](https://dl.acm.org/doi/pdf/10.1145/3173574.3173748).
- "Fork It" (Weinman et al., CHI 2021) gives notebooks forkable interpreter states for exploring alternatives. It had 6 formative interviews, and 11 professional data scientists in the evaluation found it useful for exploring alternatives and debugging. Source: [ACM DL](https://dl.acm.org/doi/abs/10.1145/3411764.3445527).
- A third-party notebook-comprehension study (2023) found that documenting the analysis process, **decisions and dead ends** makes them explicit, but that public notebooks usually lack such documentation. Source: [PMC10034906](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC10034906/).
- [C] Collins 1974, the TEA laser study: laboratories that worked only from written sources failed to build a working TEA laser. Success came only after personal contact with a lab where one worked. This is the classic finding on tacit knowledge. Source: [*Science Studies*](https://doi.org/10.1177/030631277400400203) [UV].
- **Decision records, an analogue from software:** Architecture Decision Records record **context, decision, status and consequences** for each significant decision. Their status (proposed, accepted, superseded) makes it explicit which decision is current. Source: [Nygard 2011](https://cognitect.com/blog/2011/11/15/documenting-architecture-decisions) [UV].

**What incoming researchers lack.** This list is synthesised from the sources above:
- **Where is it:** data location (faculty and UofT interviews; OSU).
- **Is it still there:** Vines et al.
- **Which version is final:** informal versioning, as in Kery et al.
- **What was tried and failed:** dead ends are undocumented (PMC10034906).
- **Why it was decided:** rationale is the provenance type tools do not capture (Ragan et al.).
- **How it is actually done:** tacit skill (Collins).

### Inferences
- A handoff-ready record needs, for each claim or result:
  - its **location and canonical version** (an explicit final or superseded status, as in ADRs);
  - **attempts tried and abandoned, with reasons**;
  - the **decision rationale**;
  - a **named contact or owner**.

  Workflow provenance covers none of these.
- Because informal workarounds (commented code, duplicate cells) are how people actually keep alternatives, the tool should let users mark an attempt as "abandoned, because …" at very low cost, rather than demand formal branching.
- Tacit knowledge (Collins) limits any tool. A handoff record should at least point to *who to ask* and *what to watch for*.

### Gaps
- I found no large quantitative survey that directly measures knowledge loss when lab members leave; existing evidence is interview-based, from single institutions.
- I found no empirical studies of decision logs or design-rationale capture in **laboratory research**, as opposed to software and HCI.
- I did not find studies of structured offboarding or onboarding protocols in academic labs.

---

## 5. Collaboration tools and fragmentation

### Takeaway
Groups combine several tools, typically GitHub plus Slack plus email plus file storage. They do this even when one tool could store the data. ELN adoption in academia has lagged: in a 2017 chemistry survey, about 11% of groups used one. Peer-reviewed evidence specifically on fragmentation across drives, Git, ELNs, chat and Overleaf in **science labs** is sparse; most of the evidence comes from data-science and software teams.

### Cited Findings
- Zhang, Muller and Wang (CSCW 2020), "How do Data Science Workers Collaborate?":
  - GitHub and Slack were the most-mentioned project-management tools, with email and Box behind them.
  - This held across all three clusters of tool profiles, even though tools like GitHub can store and share data.
  - The sample was data-science workers in industry, not research labs.
  - Source: [arXiv 2001.06684](https://arxiv.org/pdf/2001.06684).
- An Astropy case study (CSCW 2025) of scientific open-source collaboration found GitHub to be a primary coordination tool. It reports tension between scientists' and developers' mindsets. Source: [CSCW 2025 PDF](https://www.eecg.utoronto.ca/~shuruiz/forcolab/paper/CSCW2025_Understanding_Collaboration_In_Astropy.pdf).
- A software agile-team case study used Slack as a hub to fight **channel fragmentation**. It centralised information but carried a "severe risk of overload of automatic notifications". This is a software team, not a science lab. Source: [arXiv 2004.00289](https://arxiv.org/pdf/2004.00289).
- Kramer and Bosman, a global survey on research-tool use (May 2015 to Feb 2016):
  - It covered 17 research activities.
  - Its tool database lists more than 600 tools across 30 activities in 7 workflow phases.
  - I could not confirm the final respondent count; it is often quoted as about 20,000.
  - Source: [F1000Research / PMC4934514](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC4934514/).
- ELNs (Kanza et al. 2017, *J. Cheminformatics*, Dial-a-Molecule survey):
  - Awareness of ELNs was near universal, but only about **11% of groups used one** and **76%** were interested. These figures come from a secondary summary.
  - The authors concluded that "we cannot currently hope to fully replace the paper lab notebook".
  - Sources: [J Cheminf](https://jcheminf.biomedcentral.com/articles/10.1186/s13321-017-0221-3); [secondary summary (LabLynx)](https://www.lablynx.com/resources/articles/lims-vs-eln/).
- A 2018 survey of LabArchives users at UW–Madison lists paper notebooks still in use alongside the ELN. I could not extract a clean percentage. Source: [UW–Madison ELN survey report](https://eln.wisc.edu/wp-content/uploads/sites/825/2019/09/Output-Final-ELN-Survey-Report-September-2019.pdf).

### Inferences
- Fragmentation is the default and will persist. A claims-and-evidence tool should **link out** to where artefacts already live (Git commits, ELN entries, drive files, Overleaf, data portals) and keep the *relationship* (claim, evidence, check, review), rather than try to absorb storage.
- Paper and ELN coexistence means some evidence will exist only as a reference to an offline record. The model needs an "external or offline evidence, verified by X on date Y" type.

### Gaps
- I found no peer-reviewed CSCW or CHI study in this session that measures fragmentation across shared drives, Git, ELNs, Slack and Overleaf in **academic science labs** specifically. Older CSCW work on scientific collaboration (for example Paine and Lee; Birnholtz and Bietz [C]) was not reached.
- I found no quantitative data on time lost to searching across tools in labs. Vendor blogs make this claim, but they are not evidence.

---

## 6. Change awareness: learning what changed since one last looked

### Takeaway
Provenance tools increasingly support **diffing runs**: Nextflow's `lineage diff`, DVC's `dvc status`, DataLad's `rerun`. Evidence on how scientists learn about new data, re-runs or revised hypotheses is essentially absent. The best evidence on **notification fatigue** comes from software development: overload is a top complaint, push notifications are often ignored, and under overload people attend to simpler information and eventually disengage. For scientific literature, the "change" that matters most, a retraction, is mostly missed (see section 3).

### Cited Findings
- Nextflow lineage gives every run, including resumed runs, its own record. `nextflow lineage diff` compares records and `check` validates output checksums. Source: [Nextflow docs](https://nextflow.io/docs/latest/data-lineage.html).
- `dvc status` reports pipeline stages whose dependencies or parameters changed since `dvc.lock` was written. Source: [DVC docs](https://dvc.org/doc/command-reference/status) [UV].
- Software bots on open-source projects (Wessel et al. 2021):
  - Developers rated **notification overload as a significant problem**, on top of an already large volume of daily notifications.
  - Overload disrupts conversations and can lose important information.
  - The paper cites a model in which, as overload grows, users "focus on and respond to simpler information, and eventually cease active participation".
  - Source: [arXiv 2103.13950](https://arxiv.org/pdf/2103.13950).
- Automated dependency-update pull requests (Mirhosseini and Parnin 2017, 7,470 GitHub projects): projects that received pull-request notifications upgraded **1.6× as often**, but **only about one third of those pull requests were merged**, and developers were often overwhelmed. Source: [versionbot study](https://ssmirr.github.io/publications/versionbot).
- A survey of 88 developers covered the perceived costs and benefits of push-based notifications. Source: [SciTePress 2021](https://www.scitepress.org/Papers/2021/102980/102980.pdf).
- A design pattern from practice: GitHub notification emails carry the **reason** for the notification in headers (mention, review request, subscribed), so users can triage direct mentions apart from ambient activity. Source: [GitHub blog](https://github.blog/developer-skills/github/managing-large-numbers-of-github-notifications/).
- Retraction status reaches citing authors in only about 5% of post-retraction citations, and database flags lag. Sources: [Hsiao and Schneider 2021](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC9520488/); [Avenell et al. 2019](https://pmc.ncbi.nlm.nih.gov/articles/PMC6830710).

### Inferences
- "What changed since I last looked" is best served by a **per-user diff on next open**: new evidence, re-runs whose outputs differ, claims whose status changed, reviews requested. Push alerts should be reserved for **changes that affect claims I own or depend on**. The software evidence suggests that broadcasting every change leads to ignoring all of them.
- Each change notice should state its **reason**, for example "evidence you cited was re-run and differs" or "upstream source retracted", following GitHub's reason-tagging.

### Gaps
- I found no empirical study of change awareness or notification fatigue in **research tools used by scientists** (ELNs, LIMS, data portals). This is a genuine gap, not a search failure confined to one query.
- I found no data on how often scientists re-check datasets or analyses they depend on after first use.

---

## 7. Trust and independence of evidence

### Takeaway
Agreement between results is often non-independent, through:
- **shared people** (same-author replications succeed more often);
- **shared data** (duplicate trial publications inflated a meta-analytic effect);
- **shared materials** (misidentified cell lines);
- **shared software** (fMRI packages, NMR scripts);
- **shared citations** (citation amplification).

I found no formal studies of *how* scientists judge independence in practice. The documented cases show that the shared dependency was invisible at the time.

### Cited Findings
- **Shared people:** Makel, Plucker and Hegarty 2012 (*Perspectives on Psychological Science*).
  - Only **1.07%** of psychology publications were replications. A later editorial calls this a gross underestimate.
  - Replications succeeded about **92%** of the time when the original authors were involved, against about **65%** when an independent group ran them. These figures come from Nature News coverage; the abstract states the direction only.
  - Sources: [Makel et al. 2012](https://journals.sagepub.com/doi/pdf/10.1177/1745691612460688); [Nature News blog (PDF copy)](https://laplab.ucsd.edu/news/Psychologists%20do%20some%20soul-searching%20_%20Nature%20News%20Blog.pdf); [BMC Psychology critique](https://bmcpsychology.biomedcentral.com/track/pdf/10.1186/s40359-016-0135-2).
- In experimental linguistics, fewer than half of direct replications were performed by independent researchers. Source: [Glossa Psycholinguistics](https://journalpub.escholarship.org/glossapsycholinguistics/article/135/galley/964/download).
- **Shared data / duplicate data** [C]: Tramèr et al. 1997 (*BMJ*, ondansetron). Covert duplicate publication of trial data led a meta-analysis to **overestimate efficacy by 23%**. Source: [BMJ](https://doi.org/10.1136/bmj.315.7109.635) [UV].
- **Shared materials:** misidentified cell lines, with 32,755 affected articles and about 500,000 citing papers. Agreement among studies "on" a cell line is not independent if the line is actually HeLa. Source: [Horbach and Halffman 2017](https://pubmed.ncbi.nlm.nih.gov/29023500/).
- **Shared software:**
  - fMRI: the three most common packages (SPM, FSL, AFNI) shared an invalid parametric assumption for cluster inference, with false positives up to 70%. Source: [Eklund et al. 2016](https://pmc.ncbi.nlm.nih.gov/articles/PMC4948312).
  - NMR: one widely used script set gave operating-system-dependent wrong results. Source: [PMC6919963](https://pmc.ncbi.nlm.nih.gov/articles/PMC6919963).
- **Shared citations** [C]: in Greenberg 2009, citation bias and amplification made a weakly supported claim look well supported. Many citing papers traced back to a few primary sources. Source: [BMJ](https://doi.org/10.1136/bmj.b2680) [UV].
- Trust in reused data rests on documentation, the publisher's reputation and the provenance of origins. Sources: [Indiana U. 2011](https://scholarworks.iu.edu/dspace/items/44578406-d65f-43e7-9bc7-1a71bf6e8031/full); [IJDC article](https://ijdc.net/index.php/ijdc/article/download/11.1.96/427/1841).

### Inferences
- Dimensions of independence a tool could record per evidence item are:
  - samples and subjects;
  - materials (cell line, reagent lot, strain);
  - instrument;
  - code, software and version;
  - people and lab;
  - analysis decisions;
  - upstream citations or primary source.
- With these recorded, the tool can **warn when two "confirmations" share an upstream node** in the provenance graph. This uses provenance for its least-exploited purpose: judging independence.
- Same-lab or same-author replication is legitimate evidence but should be labelled as such. A display such as "2 confirmations, 1 independent" is more honest than a single count.

### Gaps
- I found no empirical study of how scientists assess the independence of two pieces of evidence in day-to-day lab work, and no evaluation of tools that flag shared dependencies.
- I did not verify the exact Makel et al. success rates in the primary text (the publisher's PDF returned 403).
- Other well-known cases of non-independent confirmation (for example, duplicated patient cohorts in COVID-19 studies, or overlapping samples in genetic association meta-analyses) were not researched in this session.
