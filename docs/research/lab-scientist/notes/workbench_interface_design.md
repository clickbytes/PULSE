# Interface design for scientific workbenches: layouts, usability evidence, attention, alarms and the IDE metaphor

Evidence labels used below: **[peer-reviewed]** journal or conference paper; **[foundational, pre-2014]** older work kept because later work builds on it; **[vendor docs]** official product documentation, which is good for facts about the product; **[vendor claim]** marketing material or consortium or vendor performance claims; **[secondary]** a summary of a standard or paper by someone else; **[opinion]** a blog, forum post or essay; **[preprint]** not yet peer reviewed. Everything under "Inferences" is my interpretation, not a finding.

---

## 1. How do established scientific tools lay out their windows, and which elements stay on screen?

### Takeaway
Most established tools have converged on a single window with several panes. A central editor or canvas sits beside a navigator or history pane, a live view of session state (variables, layers, plots), and a small status or problem indicator that is always visible. The best precedents for a Problems/Checks panel are the tools that show execution state explicitly and keep it visible: KNIME's traffic lights, Origin's recalculation locks, LabVIEW's broken Run arrow with its Error List, MATLAB's Code Analyzer message indicator and Code Issues panel, and Galaxy's history panel. Positron's builders say VS Code's extension API could not change the workbench enough, so they forked Code OSS and added a Console that drives a Session pane.

### Cited Findings

#### Posit Positron (built on VS Code)
- Positron is "built on Code OSS, the open-source foundation of Visual Studio Code." It calls itself "the next-generation data science IDE for Python, R, SQL, and more" and says it "combines the power of a full-featured IDE with interactive data science tools." **[vendor docs]** — [Positron welcome](https://positron.posit.co/welcome.html)
- It names three target groups: VS Code users who want more interactive data tooling, JupyterLab users "ready for a fuller IDE" that still supports notebooks, and RStudio users who want more customization and extensibility. **[vendor docs]** — [Positron welcome](https://positron.posit.co/welcome.html)
- **Why fork instead of writing an extension.** The FAQ says "VS Code's Extension API doesn't provide enough leverage to modify the main 'workbench' surface" and "To deliver a truly excellent data science experience, we need to change and augment core components." **[vendor docs]** — [Positron FAQ](https://positron.posit.co/faqs.html)
- **Robustness.** "Positron runs the interpreter separately from the IDE," so an R or Python crash usually does not take down the IDE. Users can switch language versions by restarting only the console. **[vendor docs]** — [Positron FAQ](https://positron.posit.co/faqs.html)
- **Console-driven state views.** Positron has "an integrated Console that drives specialized views and panes," among them the Data Explorer and the Variables pane, so users can inspect the live session. **[vendor docs]** — [Positron FAQ](https://positron.posit.co/faqs.html)
- **Concrete layout.**
  - Activity Bar on the far left (Explorer, Search, Source Control, Extensions, Assistant).
  - Primary Side Bar on the left and the Editor in the centre.
  - Panel below the editor, holding the Console, the Terminal and Output logs.
  - Secondary Side Bar on the right, switching between the **Session** pane (Variables and Plots), Connections, Help, History and Viewer.
  - Title Bar, plus a Top Bar with global tools such as file search and the **interpreter selector**.
  - Status Bar showing the git branch and cursor position.

  **[vendor docs]** — [Positron layout](https://positron.posit.co/layout.html)
- **Named presets.**
  - "Stacked" is the default: editor above, Console and Terminal below, Variables and Plots on the right. It is "Designed for interactive workflows with regular scripts or literate programming documents such as Quarto."
  - "Side-by-side" places editor and console next to each other.
  - "Notebook" "Emphasizes the editor workspace for full focus."
  - "Assistant" is centred on the AI assistant.

  A *Customize Layout…* command and a reset icon restore the defaults. **[vendor docs]** — [Positron layout](https://positron.posit.co/layout.html)
- Posit says RStudio continues. New large features go into Positron, and RStudio gets security, stability and bug fixes. Newcomers are steered to Positron, while satisfied RStudio users may stay. **[vendor docs]** — [Positron FAQ](https://positron.posit.co/faqs.html); Heise reports that Positron "explicitly does not replace RStudio" — [heise](https://heise.de/-10559714)
- Positron installs extensions from the Open VSX registry. InfoWorld attributes this to Microsoft not allowing third-party IDEs to use its marketplace. **[secondary]** — [InfoWorld](https://www.infoworld.com/article/2510428/maker-of-rstudio-launches-new-r-and-python-ide.html)
- An independent reviewer positions Positron for "Data Scientists who think RStudio is too niche yet VS Code is too general" and praises the per-column summaries in the Data Explorer. **[opinion]** — [R-bloggers review](https://www.r-bloggers.com/2024/12/positron-vs-rstudio-is-it-time-to-switch/amp/)

#### JupyterLab
- "The JupyterLab interface consists of a main work area containing tabs of documents and activities, a collapsible left sidebar, and a menu bar." **[vendor docs]** — [JupyterLab interface](https://jupyterlab.readthedocs.io/en/stable/user/interface.html)
  - The left sidebar holds the file browser, running kernels and terminals, the tab list, the table of contents, the extension manager and the cell tools inspector.
  - The column of icons that switches between these panels is explicitly called the "**Activity Bar**", the same name VS Code uses.
  - The right sidebar holds the property inspector (with a metadata editor) and the **debugger**.
- "The work area has a single current activity," and that tab is marked with a coloured top border (blue by default). Tabs can be split or dragged into panels, and moved between the sidebars, the main area and a "down area." **[vendor docs]** — same source
- *Simple Interface mode* focuses on one document without closing the others. The command palette has opened as a modal since 3.0. Shortcuts are user-configurable, and vim, emacs and Sublime keymaps are supported. **[vendor docs]** — same source

#### MATLAB
- **R2025a "new desktop".**
  - Sidebars on the left, right and bottom show docked tools, and panels toggle by clicking sidebar icons.
  - The new side panels include Debugger, Project, Source Control, Test Browser, **Code Issues** and Code Outline.
  - Figures open as tabs in a docked figure container.
  - Light, Dark and System themes are available, and the default layout is "Two Column."

  **[vendor docs]** — [MATLAB new desktop overview](https://www.mathworks.com/help/matlab/matlab_env/overview-of-new-desktop-layout.html); [MathWorks blog on R2025a changes](https://blogs.mathworks.com/matlab/?p=3695)
- Some users complain that the new sidebars hinder usability. **[opinion]** — [MATLAB Answers thread](https://www.mathworks.com/matlabcentral/answers/2184298-how-to-remove-the-gui-panel-sidebars)
- **Code Analyzer is a strong precedent for a Problems panel.** **[vendor docs]** — [MATLAB: Check code for errors and warnings](https://www.mathworks.com/help/matlab/matlab_prog/check-code-for-errors-and-warnings.html)
  - A **message indicator** at the top of the editor's indicator bar summarises the file's state: errors, warnings only, info only, or none, in which case it "becomes green." It also shows when continuous checking is disabled.
  - Clicking the indicator jumps to the first message, the first error if there is one, and each further click moves to the next. Indicator-bar markers jump to their lines.
  - Underlines are red for errors, orange for warnings and blue for info. Ctrl+M shows the message at the cursor, and a "Details" button expands it.
  - A **Fix** button (or Alt+Enter) applies a suggested fix, and "Fix All (n) Instances" handles repeated issues.
  - The **Code Issues panel** counts errors, warnings and infos. It switches between the current file and all open files, and offers per-severity toggles and a text filter.
  - Checks update as the user edits, before saving. The Code Analyzer app (R2022b) reports on a whole folder.

#### KNIME (visual workflows)
- Each node carries a **traffic light**: red means "not configured," yellow means "configured," and green means "executed." A failed run shows an **error sign** on the light. Resetting a node resets all downstream nodes, which return to "configured" with their outputs cleared. A component's outputs can be used only when every node inside it is green. **[vendor docs]** — [KNIME Workbench Guide](https://docs.knime.com/2020-07/analytics_platform_workbench_guide/index.html); [KNIME Components Guide](https://docs.knime.com/latest/analytics_platform_components_guide/index.html)
- A community user points out that green only means the node ran without error, not that the data is correct. **[opinion]** — [KNIME forum](https://forum.knime.com/t/check-node/89494)

#### Galaxy (web workflow platform)
- Galaxy has three panels: tools on the left, analysis and results in the centre, and the **history** on the right. **[secondary/tutorial]** — [TAMU Galaxy intro](https://cpt.tamu.edu/bich464/doc/Galaxy.html). The 2010 paper names a navigation bar, tool panel, detail panel and history panel. **[foundational, pre-2014]** — [Goecks et al. 2010, Genome Biology](https://genomebiology.biomedcentral.com/articles/10.1186/gb-2010-11-8-r86)
- Galaxy tracks provenance automatically. Each history item records its format, genome build, and the tool and parameters that produced it. Users can extract a workflow from a history and rerun steps. **[peer-reviewed]** — [Galaxy 2016 update, NAR (PMC4987906)](https://pmc.ncbi.nlm.nih.gov/articles/PMC4987906)

#### LabVIEW (instrument control and visual programming)
- Each VI has a front panel and a block diagram. A **broken Run arrow** signals that a VI cannot run. Clicking it, or choosing View » Error List, opens the **Error List window**. **[vendor docs]** — [NI: Error List Window](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/dialog-boxes/error-list-window.html)
  - "Show Error" highlights the faulty area without closing the list.
  - "Help" opens step-by-step fix instructions.
  - Broken items carry a **red glyph** and sort to the top. Items marked with a **pencil icon** are causing errors elsewhere because they are being edited. Items with **no icon** are broken only because something they depend on is broken, which separates root causes from consequences.
- "Warnings do not prevent you from running a VI. Errors, however, can break a VI." A separate Warnings button appears next to Run. **[vendor docs]** — [NI: Correcting broken VIs](https://www.ni.com/docs/en-US/bundle/labview/page/correcting-broken-vis.html)

#### OriginLab Origin (data analysis and graphing)
- Results of analyses carry a **lock icon**. Green means up to date. Yellow means a recalculation is pending, for example after source data changed in Manual mode, and clicking the lock recalculates. Red means something prevents recalculation. The lock colours can be customised. **[vendor docs]** — [Origin FAQ-277: is an analysis result up to date?](https://www.originlab.com/doc/Quick-Help/Recaculation-Status); [Origin: recalculating analysis results](https://www.originlab.com/doc/Origin-Help/AnalyDialog-Recalculate); [Origin FAQ-354: lock colour](https://docs.originlab.com/quick-help/change-lock-color/)
- The Standard toolbar's Recalculate button is green when nothing is pending and yellow when updates are pending, and one click updates every pending result in the project. Analysis dialogs default to Manual recalculation. **[vendor docs]** — [Origin Standard Toolbar](https://docs.originlab.com/origin-help/standard-toolbar/); [Origin recalculation docs](https://www.originlab.com/doc/Origin-Help/AnalyDialog-Recalculate)

#### GraphPad Prism
- The **Navigator** has five fixed folder types: data tables, info sheets, results, graphs and layouts. Users cannot add folders. **[vendor docs]** — [Prism: Using the Navigator](https://graphpad.com/guides/prism/latest/user-guide/using_prism_navigator.htm)
- "Everything is hot linked." Editing or replacing data recomputes the linked analyses and redraws the linked graphs. A **Family** folder lists every sheet linked to the current one, and results are nested under the data they analyse. **[vendor docs]** — [Prism: Everything is hot linked](https://graphpad.com/guides/prism/latest/user-guide/everything_is_hot_linked.htm); [Prism: Families of sheets](https://graphpad.com/guides/prism/latest/user-guide/families_of_sheets.htm)

#### napari (multi-dimensional image viewer)
- The viewer is organised into a main canvas, a layer list, layer controls, new-layer buttons, viewer buttons, a console, dimension sliders, a status bar and, in newer versions, a menu bar. A dimension slider appears only for data above 2D, one per extra dimension. Each layer row has a visibility toggle and a type icon. **[vendor docs]** — [napari viewer tutorial (dev)](https://napari.github.io/dev/tutorials/fundamentals/viewer.html)
- "Starting with release 0.6.0, you can use the command palette to launch any command via Command/Ctrl+Shift+P." The IPython console opens from the far-left viewer button. Help › Take a tour gives an interactive overview. **[vendor docs]** — [napari: Tour of the viewer](https://napari.org/stable/getting_started/viewer.html)

#### Observable and reactive notebooks (newer tools)
- Observable runs cells in **topological order** of their references, not in page order. Mutable state is opt-in through a `mutable` operator, and circular definitions show errors on both cells. **[vendor docs]** — [Observable JavaScript docs](https://observablehq.com/documentation/cells/observable-javascript)
- marimo says its reactive model removes hidden state and gives a deterministic execution order, but it notes that mutating an object does not trigger reruns. **[vendor docs]** — [marimo reactivity guide](https://docs.marimo.io/guides/reactivity.html)
- A 2025 preprint finds that a test notebook produces undefined behaviour in Observable and marimo, though not in IPyflow. It argues that the claims of consistent reactive state hold only partly. **[preprint]** — [When Are Reactive Notebooks Not Reactive? (arXiv 2511.21994)](https://arxiv.org/html/2511.21994)

#### Benchling (lab platform)
- A notebook **entry** is a digital notebook page. The **Registry** holds registered biological entities, and **Inventory** models physical storage. Registry entities can be linked into entries, and inventory tables inside an entry can create and fill containers or plates. Project, Registry and Inventory each have their own search. **[secondary guide based on vendor docs]** — [DTU Biosustain Benchling core concepts](https://biosustain.github.io/benchling-resources/guides/introduction.html); [Benchling Registry help](https://help.benchling.com/hc/en-us/articles/9684259067917)

### Inferences
- **Persistent elements recur across tools:**
  - a navigator or project tree (Positron Explorer, JupyterLab file browser, Prism Navigator, Origin Project Explorer);
  - live session or state inspection (Positron Session pane, napari layer list, MATLAB Workspace);
  - a provenance or history pane (Galaxy history, Positron History, Prism Family);
  - a compact, always-visible health indicator (MATLAB message indicator, KNIME lights, Origin locks, LabVIEW Run arrow).

  A PULSE layout with an Activity Bar, side views, editor tabs, a properties panel, a Problems/Checks bottom panel and a status bar matches this pattern closely.
- Several scientific tools separate "**stale / needs re-run**" (Origin yellow lock, KNIME yellow light after a reset) from "**error**" (red). VS Code's Problems panel has no native "stale" state. A Checks panel for research probably needs a third state besides pass and fail: *out of date because its inputs changed*.
- LabVIEW separates **root-cause items from dependent items**. This is directly useful when one bad input invalidates many downstream checks: show the cause first and collapse its consequences.
- Positron's experience suggests that adapting VS Code for scientists required changing the workbench itself (a console-driven Session pane, a separately run interpreter, layout presets named after workflows), not only adding extensions.

### Gaps
- I did not verify current documentation for **RStudio** (believed to be a four-pane layout: source, console, environment/history, files/plots/help), **Spyder** (editor, IPython console, Variable Explorer, Plots, Help, modelled on MATLAB), **Orange** (widget canvas), **ImageJ/Fiji** (a small toolbar window with separate floating image, Log and Results windows), **Dotmatics** and **Stencila**. These descriptions come from my background knowledge and should be checked before use.
- I found no public design rationale from Posit beyond the FAQ, layout and welcome pages, such as UX research reports or interviews quantifying what users asked for. Talks by Julia Silge and Isabel Zimmerman exist as videos and were not transcribed.
- JupyterLab's status bar contents (kernel status and others) are not described on the interface page I fetched.

---

## 2. What do usability studies say about scientists as software users?

### Takeaway
Scientists are mostly self-taught programmers who spend a large share of their time on software. Studies of notebooks find hidden and out-of-order state, crashes, weak versioning and poor reproducibility as dominant pain points, and only about 4% of public notebooks reproduce their stored results. Exploratory work produces informal versioning habits, such as copying code and commenting it out, rather than disciplined software engineering. I found no direct quantitative evidence on preference for a GUI over code.

### Cited Findings
- **Training and time.** "Scientists typically spend 30% or more of their time developing software," and "90% or more of them are primarily self-taught." The paper cites Hannay et al. 2009 and Prabhu et al. 2011 for both figures. **[peer-reviewed]** — [Wilson et al. 2014, PLoS Biol](https://journals.plos.org/plosbiology/article?id=10.1371/journal.pbio.1001745)
- Hannay et al. surveyed about 2,000 scientists in 2008. They found that the knowledge needed to build and use scientific software comes mainly from **peers and self-study**, not formal education. **[foundational, pre-2014]** — [Hannay et al. 2009 (PDF)](https://files.software-carpentry.org/training-course/2012/08/hannay-survey-2009.pdf)
- **UK Research Software Survey 2014** (Software Sustainability Institute): 417 respondents from 15 Russell Group universities, a 3% response rate. **[survey, grey literature]** — [Times Higher Education](https://www.timeshighereducation.com/news/researchers-relying-on-diy-software-programs/2017315.article); [dataset, Zenodo](https://www.doi.org/10.5281/ZENODO.14809)
  - 92% use research software.
  - 69% say their research would not be practical without it.
  - 56% develop their own software, and **21% of those have had no training** in software development.
- **Notebook pain points** (Chattopadhyay et al., CHI 2020): interviews with 20 data scientists and a survey of 156 produced nine pain points. **[peer-reviewed]** — [Chattopadhyay et al. 2020 (PDF)](https://microsoft.com/en-us/research/uploads/prod/2020/03/chi20c-sub8173-cam-i16.pdf)
  1. **Setup**: loading and cleaning data is "a tortuous, multi-step, manual process."
  2. **Explore and Analyze**: "an unending cycle of copy-paste and tweaking," worse with feedback latency and kernel crashes. One participant: "I need immediate feedback… I don't want to execute everything again."
  3. **Manage Code**: "Debugging is a horrible experience, copying the code over to do the debugging outside [in the IDE], and copying it back."
  4. **Reliability**: kernel crashes and inconsistent data.
  5. **Archival**: "using any kind of versioning mechanism for notebooks is just a complete and utter failure."
  6. **Security**: credentials visible to others.
  7. **Share and Collaborate**.
  8. **Reproduce and Reuse**.
  9. **Notebooks as Products**: deployment needs "DevOps skills that are outside the core skill set of data scientists."

  Participants also said it is often "easiest to just restart and run the whole notebook again." Among respondents, 53% used notebooks more than five times a week.
- **Hidden state and reproducibility at scale** (Pimentel et al., MSR 2019): about 1.4 million GitHub notebooks were analysed. **[peer-reviewed]** — [Pimentel et al. 2019 (PDF)](https://leomurta.github.io/papers/pimentel2019a.pdf)
  - Of **863,878 attempted executions, only 24.11% ran without errors and only 4.03% produced the same results**.
  - Among 912,343 notebooks whose execution order could be determined, **36.36% had cells executed out of order**.
  - **76.90% had at least one "skip"** in the execution counters, meaning executions with no visible definition, which may indicate hidden state.
  - 59.07% of executed notebooks end with empty cells.
- **Exploration versus explanation** (Rule, Tabard and Hollan, CHI 2018): about 1.25 million notebooks were analysed, roughly 95% of public GitHub notebooks in July 2017. Published notebooks are often loose collections of scripts and notes, or lack explanatory text, and they are usually combined with emails and other media rather than telling a story alone. The authors document a "tension between exploring data and explaining process." **[peer-reviewed]** — [Rule et al. 2018 (NSF PAR)](https://par.nsf.gov/servlets/purl/10064423)
- **Informal versioning** (Kery, Horvath and Myers, CHI 2017): data scientists "often rely on informal versioning interactions like copying code, keeping unused code, and commenting out code." The paper proposes Variolite for lightweight local versioning. **[peer-reviewed]** — [CMU HCII summary of Variolite](https://hcii.cmu.edu/news/chi-preview-variolite-supporting-exploratory-programming-data-scientists)
- **Exploratory programming** (Kery and Myers, VL/HCC 2017) is a practice "where programmers actively experiment with different possibilities using code" when behaviour cannot be specified in advance. The paper frames it along four dimensions: application, required code quality, ease of exploration and process. **[peer-reviewed]** — [Kery & Myers 2017](https://scispace.com/papers/exploring-exploratory-programming-cppsrw85aj)
- **Electronic lab notebook (ELN) adoption** (Kanza et al. 2017): a survey of 228 people, focus groups and lab observations with physicists, chemists and biologists. Despite "countless" ELNs, none has become a "key player," and the scientific community is still resistant to them. **[peer-reviewed]** — [Kanza et al. 2017, J Cheminform](https://jcheminf.biomedcentral.com/track/pdf/10.1186/s13321-017-0221-3)
- **Software engineering versus computational science** (Johanson and Hasselbring 2018): a review of about 50 case studies and surveys found 13 recurring characteristics of scientific software development. They fall into three groups: the nature of scientific challenges, the limitations of computers, and the culture of science. "Modern software engineering practices are rarely employed." **[peer-reviewed]** — [Johanson & Hasselbring 2018 (preprint)](https://eprints.soton.ac.uk/488709/)
- **Testing** (Kanewala and Bieman 2014): a review of 62 studies found two kinds of challenge. Some come from the software itself, especially the lack of a **test oracle**. Others arise "because scientific software is developed by scientists." **[peer-reviewed]** — [Kanewala & Bieman 2014 (arXiv)](https://arxiv.org/abs/1804.01954)

### Inferences
- The common complaints map onto workbench features:
  - **hidden state** suggests the state view should show what is live and what is stale;
  - **unclear errors** suggest that problems should link to their location and offer fixes;
  - **lost work and versioning failure** suggest automatic snapshots and history;
  - **too many windows** and copying code between notebook and IDE suggest one integrated window.

  Positron's FAQ also cites interpreter crashes, which it addresses by running the interpreter separately.
- Because most scientists are self-taught, the learning cost of any IDE-style surface must be low. Progressive disclosure (section 4) and sensible defaults matter more than they do in tools for professional developers.

### Gaps
- I found **no quantitative study comparing scientists' preference for GUI and code** in this session.
- **US-RSE** survey figures and recent Software Sustainability Institute surveys (after 2014) were not retrieved.
- I did not locate studies that quantify scientists' tolerance for complexity, or that compare "too many windows" across tools.
- Prabhu et al. 2011, the second source behind the 30% and 90% figures, was not checked directly.

---

## 3. Attention, interruptions, notifications and alarm management: what transfers to a Problems/Checks panel?

### Takeaway
Interruptions are frequent and costly. After an alert, people take minutes to return to their task, and about a quarter of alerts divert them from the window they had been using for more than two hours. Visible cues and saved context speed resumption, and deferring notifications to breakpoints reduces frustration. Clinical and control-room research shows that floods of alarms that need no action cause desensitisation, which is linked to deaths. Mature alarm practice keeps alarm rates very low, and alarms are meant to require action. Displays stay quiet when the process is normal and use redundant coding when it is not.

### Cited Findings

#### Interruption and resumption
- **Iqbal and Horvitz, CHI 2007** (field study, 27 people, 2,267 hours over two weeks). **[foundational, pre-2014; peer-reviewed]** — [Iqbal & Horvitz 2007 (PDF)](https://www.erichorvitz.com/CHI_2007_Iqbal_Horvitz.pdf)
  - **Alert rate**: 4.28 email alerts and 3.21 IM alerts per hour, 3.74 per hour overall.
  - **Response**: 40.8% of email alerts were answered immediately (under 15 s), and 71% of IM alerts were.
  - **Return time**: the average time to return to *any* suspended application was 9 min 33 s after email alerts and 8 min after IM alerts.
  - **Resumption phase**: about 16 min 33 s after an immediate email response before the user regained the application state they had before the suspension, and about 11–12 min for IM.
  - **Long diversions**: "On average, 27% of the alerts resulted in users being diverted from these prior active windows for more than 2 hours."
  - **Short focus**: tasks focused on for less than 5 minutes before suspension had a 10% chance of not being resumed within 2 hours.
  - **Visibility cues**: suspended windows that were less than 25% visible took significantly longer to return to than windows more than 75% visible (email: t(20)=3.131, p<0.005).
  - **Design implications given**:
    - "Provide visual indicators of occluded application windows."
    - Keep "reminder icons of suspended applications or tasks in a visible area."
    - "Automatically save task context on suspension," including multi-application context such as a paper, a spreadsheet and a statistics package.
- **Mark, González and Harris, CHI 2005**: information workers average little time in each "working sphere" before switching, and "57% of their working spheres are interrupted." **[foundational, pre-2014; peer-reviewed]** — [No Task Left Behind (academia.edu)](https://www.academia.edu/1000055/No_task_left_behind). A secondary summary of the same research line gives about 12 minutes per working sphere and about 3 minutes per task. **[secondary]** — [Spinuzzi summary](https://spinuzzi.blogspot.com/2005/11/reading-roundup-gonzalez-and-mark-on.html?m=1)
- The widely quoted "interrupted work resumed on average in **23 min 15 s**" appears in Mark's 2008 conference slides. Its underlying study is unclear, and it is often misattributed to the CHI 2008 paper. **Weakly sourced: do not cite as a peer-reviewed result.** — [Mark, KM Forum 2008 slides](https://isr.uci.edu/events/KM-Forum-2008/presentations/Mark-KM-Forum08.pdf)
- **Mark, Gudith and Klocke, CHI 2008** (lab experiment answering emails, measured with NASA-TLX): interrupted participants finished faster but reported higher stress, frustration, time pressure and effort. The study found no significant difference in errors. "People compensate for being interrupted with a faster and more stressful working style." **[foundational, pre-2014; peer-reviewed]** — [Mark et al. 2008 (PDF)](https://www.ics.uci.edu/~gmark/chi08-mark.pdf)
- **Parnin and Rugaber 2011**, about 10,000 recorded programming sessions from about 85 programmers. Secondary sources give 85 or 86, which is unresolved. "Only 10% of the sessions have programming activity resume in less than 1 min after an interruption." Recovery strategies include returning to the last edit location, notes and markers, and running the program. **[peer-reviewed]** — [Parnin & Rugaber (PDF)](https://sites.cc.gatech.edu/reverse/repository/resumptionstrategies.pdf)
- **Parnin and DeLine, CHI 2010**: developers given automatic resumption cues completed tasks with **twice the success rate** of those who relied on note-taking alone. **[foundational, pre-2014; peer-reviewed]** — [Microsoft Research](https://www.microsoft.com/en-us/research/publication/evaluating-cues-for-resuming-interrupted-programming-tasks/)

#### Notification timing and cost
- **Iqbal and Bailey, CHI 2008** (OASIS): deferring notifications to **breakpoints** between subtasks reduced frustration and reaction time compared with immediate delivery. The best kind of breakpoint depends on the notification's content. **[foundational, pre-2014; peer-reviewed]** — [Iqbal & Bailey tech report (IDEALS)](https://www.ideals.illinois.edu/items/10880); [ACM DOI 10.1145/1357054.1357070](https://mijn.bsl.nl/doi/10.1145/1357054.1357070)
- **Stothart, Mitchum and Yehnert 2015** (166 students, sustained-attention task, SART): receiving a call or text notification *without responding* increased errors. The size of the effect was similar to active phone use, possibly through mind-wandering. **[peer-reviewed]** — [APS summary of JEP:HPP 41(4)](https://www.psychologicalscience.org/news/motr/youre-distracted-even-when-you-ignore-that-text.html)

#### Alarm management (process industry: ISA-18.2 and EEMUA 191)
- **Target rates.** The long-term average in steady operation should be **fewer than 1 alarm per 10 minutes** per operator, and fewer than 10 alarms in the first 10 minutes after a major upset. **[secondary, attributed to EEMUA 191 and ISA-18.2]** — [ABB SCADA alarm management white paper](https://library.e.abb.com/public/72f20c70c7b44d889d463db81df5c38d/SCADA%20Alarm%20Management%20White%20Paper.pdf)
- **Flood definition** (EEMUA 191): a flood starts in a 10-minute period with **more than 10 new alarms** and continues until a 10-minute interval with fewer than 5. **[secondary]** — [IChemE lead process-safety metrics](https://www.icheme.org/media/17392/lc-0151_21-lead-process-safety-metrics-alarm-rationalisation-final.pdf)
- **Rate bands** (vendor reporting categories, not standard text): 0–1 alarms per 10 minutes is "acceptable," 2–4 "manageable," 5–9 "demanding," and 10 or more "unacceptable." **[vendor claim]** — [Emerson: Alarm management by numbers](https://d1-live.emerson.com/documents/automation/article-alarm-management-by-numbers-deltav-en-38292.pdf)
- **Benchmarking.** An ASM Consortium study of 37 consoles found that only 2 came close to the guideline for alarm rates during upsets. **[foundational, pre-2014; consortium report]** — [Honeywell/ASM 2005 benchmarking](https://process.honeywell.com/content/dam/process/en/documents/document-lists/doc_asm-consortium/white-papers/February%2028%202005%20-%20Acheiving%20Effective%20Alarm%20System%20Performance%20Benchmarking.pdf)
- **The standards themselves were not read.** ISA-18.2 and EEMUA 191 are paywalled, so exact clauses (the definition of an alarm as something that requires a response, the priority distribution, shelving) are unverified here.

#### High-performance HMI (ISA-101 lineage)
- Hollifield recommends **grey backgrounds and muted colours** to reduce glare, with the palette and each colour's meaning fixed in advance. He calls changing only the colour of a value for an alarm poor practice and recommends **redundant coding by shape, colour and text**. **[secondary, by an ISA-101 committee member]** — [Hollifield, "The High Performance HMI" (ISA)](https://www.isa.org/web/acom/article/the-high-performance-hmi)
- Hollifield also pushes back on the idea that a display must be entirely grey to count as high-performance. **[secondary]** — [Control Engineering](https://www.controleng.com/high-performance-hmis-designs-to-improve-operator-effectiveness/)
- An ASM Consortium slide claims that effective display design gave "38% better event detection before alarm," a 41% improvement in time to solve problems, and 26% more scenarios completed successfully. The sample size and methods are not given on the slide. **[vendor claim / consortium]** — [ASM presentation 2017](https://process.honeywell.com/content/dam/process/en/documents/document-lists/doc_asm-consortium/presentations/September%2014%202017%20ASM%20Ammonia%20Safety%20Conference.pdf)

#### Clinical alarm fatigue
- Between **72% and 99%** of clinical alarms are false, according to Sendelbach and Funk 2013. **[peer-reviewed review, via AHRQ]** — [AHRQ/NCBI Bookshelf](https://www.ncbi.nlm.nih.gov/books/NBK555522/). A 2022 systematic review clarifies that the figure covers both technically false alarms and alarms that are true but **not actionable**. — [Frontiers in Digital Health 2022](https://www.frontiersin.org/journals/digital-health/articles/10.3389/fdgth.2022.843747/full)
- **Drew et al., PLoS ONE 2014** (5 adult ICUs at UCSF, 461 patients, 31 days). **[peer-reviewed]** — [Drew et al. 2014 (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC4206416)
  - **2,558,760 alarms** were recorded.
  - 381,560 were audible, a burden of **187 audible alarms per bed per day**.
  - **88.8% of 12,671 annotated arrhythmia alarms were false positives**. Causes included inappropriate settings and non-actionable events.
  - The UCSF press release applies the 88.8% figure to a larger denominator, which conflicts with the abstract.
- **Joint Commission Sentinel Event Alert 50** (April 2013). **[regulator/accreditor report]** — [Joint Commission SEA 50](https://digitalassets.jointcommission.org/api/public/content/f65e5c9df2b94000a99445e0a7877007); [AHRQ PSNet summary](https://psnet.ahrq.gov/issue/medical-device-alarm-safety-hospitals)
  - **80 alarm-related deaths** were recorded between January 2009 and June 2012, and FDA MAUDE recorded 566 alarm-related deaths between January 2005 and June 2010.
  - "85 to 99 percent of alarm signals do not require clinical intervention."
  - The alert warns that these data are not epidemiological.

#### Situation awareness and the "dark cockpit"
- **Endsley 1995**, *Human Factors* 37(1):32–64: situation awareness (SA) as three hierarchical levels. Level 1 is **perception** of elements, Level 2 is **comprehension** of their meaning, and Level 3 is **projection** of future status. It is the most widely adopted SA framework, and it has also been criticised. **[foundational, pre-2014; peer-reviewed]** — [DOI 10.1518/001872095779049543 (bibliographic record)](https://www.bibsonomy.org/bibtex/1f9e1d1ecb6c7eb71867f8d1370ea7c71/cschie); [2015 JCEDM paper on SA criticisms](https://journals.sagepub.com/doi/10.1177/1555343415572631)
- **Airbus "dark cockpit."** An Airbus presentation lists "Dark Cockpit Concept, No White Lights, System is set, Fit to fly." Overhead-panel lights appear only "to indicate where an action is" needed. **[vendor docs]** — [Airbus at ICAO AFI FOSAS 2017](https://www2023.icao.int/ESAF/Documents/meetings/2017/AFI%20FOSAS%202017/Day%201%20Docs/Day_1_2_Airbuspihlo.pdf); [Airbus A330neo cockpit commonality](https://www.airbus.com/sites/g/files/jlcbta136/files/2021-10/A330neo-cockpit-commonality-with-A350-innovations.pdf)
- A claimed downside is that an all-dark panel can be read as "all normal" even when something has failed. Not all manufacturers follow the philosophy. **[opinion, low authority]** — [PPRuNe thread](https://www.pprune.org/safety-crm-qa-emergency-response-planning/499611-dark-cockpit-philosophy.html)

### Inferences
These are lessons for a research tool's Problems/Checks panel. Each is my synthesis, not a tested result in a research-tool setting.
1. **An unsolicited-interruption budget.** Treat anything that pops up, makes a sound or steals focus as an "alarm" and keep it rare, in the spirit of fewer than 1 per 10 minutes. Everything else goes into the panel and its badge count without interrupting. Bursts of more than about 10 new items should be **grouped into one flood entry** (for example, "37 checks failed after re-import") rather than listed one by one.
2. **Only actionable items should be alarms.** The clinical data show that alarms which need no action cause desensitisation. Severity should therefore mean "needs action now," "needs action before publishing or export," and "info." Purely informational items should never interrupt.
3. **Quiet when normal, but never ambiguous.** Adopt the dark-cockpit idea that nothing is highlighted when everything is fine. Also borrow MATLAB's green indicator, an explicit positive state such as "0 problems · 14 checks passed · last run 12:04", so that "dark" cannot be confused with "not running" or "checks disabled". MATLAB shows a separate "Continuous code checking disabled" state for exactly this reason.
4. **Redundant coding.** Combine shape, text and colour, as in ISA-101 and Hollifield. This also covers colour-vision deficiency (section 6).
5. **Root cause before consequences.** Follow LabVIEW's red glyph, pencil and no-icon split, and KNIME's downstream reset. Show the upstream failure, collapse its dependents, and keep **stale** (yellow, "inputs changed, re-run needed") separate from **failed**.
6. **Every item is navigable and fixable.** Clicking jumps to the location, as LabVIEW's "Show Error" and MATLAB's indicator do. Offer a fix where one exists (MATLAB Fix and Alt+Enter, "Fix All (n)") and help text (LabVIEW Help).
7. **Deliver at breakpoints.** Hold non-urgent results until a natural boundary, such as the end of a run, saving, or switching tabs (Iqbal and Bailey).
8. **Support resumption.** Keep suspended work visible (Iqbal and Horvitz's visibility effect). Save the whole task context automatically, meaning open tabs, cursor positions and the last check run. On return, offer a "where you left off" cue: Parnin and DeLine found that cues doubled success.
9. **Situation awareness.** Map Endsley's levels onto the tool:
   - Level 1 (perception): status bar counts.
   - Level 2 (comprehension): the Problems/Checks panel, with grouping and explanations.
   - Level 3 (projection): what will break if this is not fixed, for example "export will be blocked" or "3 figures depend on this table".

### Gaps
- The exact normative text of ISA-18.2 and EEMUA 191 was not available: priority distributions, shelving and suppression rules, and "stale" and "chattering" alarm definitions.
- I found no study testing alarm-management principles in research or data-science software specifically. The transfer is by analogy.
- The ASM 38/41/26% figures lack published methods in the source I found.

---

## 4. What evidence exists on glanceable status, badges, overview-plus-detail, information scent and progressive disclosure for expert users?

### Takeaway
The foundational HCI literature supports overview-plus-detail designs and progressive disclosure with **at most two levels**. Information-foraging research shows that programmers navigate by following "scent" (cues to where relevant information lies) more than by testing hypotheses. Direct experimental evidence on IDE status bars and badges is thin. The strongest related finding is that visible cues speed people's return to suspended work.

### Cited Findings
- Cockburn, Karlson and Bederson classify interfaces that combine focus and context into four types:
  - **overview+detail**: spatial separation of the two views;
  - **zooming**: temporal separation;
  - **focus+context**: one continuous view, such as fisheye;
  - **cue-based** techniques that highlight or suppress information.

  They close with design guidelines. **[foundational, pre-2014; peer-reviewed survey]** — [Cockburn et al., ACM Computing Surveys 41(1) (PDF)](https://www.microsoft.com/en-us/research/wp-content/uploads/2008/01/cockburn-ComputingSurveys09.pdf)
- Nielsen (2006) defines progressive disclosure as deferring "advanced or rarely used features to a secondary screen." It "helps novice users avoid mistakes," and experts "avoid having to scan past a large list of features they rarely use." "Designs that go beyond 2 disclosure levels typically have low usability." It requires the right split between initial and secondary features, and it "must be obvious how users progress" from one level to the next. **[practitioner guidance, NN/g]** — [Nielsen, Progressive Disclosure](https://www.nngroup.com/articles/progressive-disclosure/)
- Lawrance et al. (IEEE TSE 2013) studied 10 professional programmers debugging real open-source code. Their verbal reports were about following **scent** far more often than about hypotheses, and a model that included scent predicted navigation better than models without it. The earlier PFIS model (CHI 2008) came close to aggregated human navigation decisions. **[peer-reviewed]** — [Lawrance et al. 2013 (PDF)](https://web.engr.oregonstate.edu/~burnett/Reprints/TSE-IFT-2013-asprinted.pdf)
- Suspended windows that were more than 75% visible were returned to significantly faster than windows that were less than 25% visible. **[peer-reviewed]** — [Iqbal & Horvitz 2007](https://www.erichorvitz.com/CHI_2007_Iqbal_Horvitz.pdf)
- Products already use summary-then-detail designs:
  - MATLAB: the message indicator is the summary, the Code Issues panel shows counts by severity, and both lead to the code location. **[vendor docs]** — [MATLAB Code Analyzer](https://www.mathworks.com/help/matlab/matlab_prog/check-code-for-errors-and-warnings.html)
  - Origin: the toolbar Recalculate button shows project-wide staleness, and per-result locks show where it is. **[vendor docs]** — [Origin Standard Toolbar](https://docs.originlab.com/origin-help/standard-toolbar/)
  - Prism: the Family folder shows a sheet's dependency neighbourhood. **[vendor docs]** — [Prism Families](https://graphpad.com/guides/prism/latest/user-guide/families_of_sheets.htm)
- Receiving a notification without acting on it still harms sustained attention. **[peer-reviewed]** — [Stothart et al. 2015 via APS](https://www.psychologicalscience.org/news/motr/youre-distracted-even-when-you-ignore-that-text.html)

### Inferences
- A three-step chain, **status-bar summary → Problems/Checks panel → source location**, fits overview+detail. The jump to source is navigation rather than a third disclosure level, so it keeps within Nielsen's two-level limit.
- Badges should be **passive and counted**, not animated or toast-style. The Stothart result implies that even ignored notifications cost attention. A count that changes quietly in the status bar is the least intrusive cue that still conveys scent.
- Items in the Problems panel need strong scent: a specific title, the affected object (dataset, figure, sample) and the action required. Generic messages such as "Check failed" give users nothing to follow.

### Gaps
- I found no controlled study of IDE status bars, activity-bar badges or VS Code's Problems panel specifically.
- Pirolli and Card's 1999 information foraging theory paper (foundational) was not fetched in this session. The Lawrance et al. paper builds on it.
- The empirical comparisons in Cockburn et al. (when overview+detail beats zooming) were not extracted. Only the taxonomy is confirmed.

---

## 5. Bench versus desk: when does a scientist need quick capture rather than a full workbench?

### Takeaway
At the bench, gloves, sterile or contained workspaces and hands occupied by samples make keyboard-and-mouse workbenches impractical. Voice and hands-free capture prototypes exist, motivated by these constraints, but lab jargon that differs between labs makes them hard to build. ELN adoption is still resisted. I found no strong peer-reviewed evidence on tablets or large-type bench modes.

### Cited Findings
- Gloved workers must take off gloves to set a timer or take a note, which risks contaminating objects. "Removing and reinserting gloved hands is even more time-consuming under a laminar flow bench." Lab vocabulary "is different in almost every lab," which complicates voice interfaces. **[peer-reviewed]** — [Rainbow voice interface, Scientific Reports 2023](https://www.nature.com/articles/s41598-023-46185-x.pdf)
- A voice-control prototype for OpenFlexure microscopes targets microbiological safety cabinets, where "a researcher could be wearing gloves that prevent fine motor action." **[preprint]** — [OpenFlexure voice control (arXiv 2209.14947)](https://arxiv.org/abs/2209.14947v2)
- Voice-controlled tools "allow researchers to work hands-free — particularly useful when working in a fume cupboard or handling sensitive samples." **[journalism, Nature 2020]** — [Nature feature (PDF)](https://media.nature.com/original/magazine-assets/d41586-020-01683-0/d41586-020-01683-0.pdf)
- Talk2Lab is a voice-assistant prototype that gives laser-lab scientists hands-free access to equipment data. **[preprint / report]** — [Talk2Lab (Southampton eprints)](https://eprints.soton.ac.uk/441022/1/Talk2Lab_The_Smart_Lab_of_the_Future.pdf)
- A vendor claims its assistant means "no need to look away or deglove." **[vendor claim]** — [AWS/LabVoice blog](https://aws.amazon.com/blogs/startups/how-labvoice-aws-are-expanding-accessibility-in-research-labs-2/?trk=test)
- ELNs face adoption barriers, and the community is "still resistant" to them. **[peer-reviewed]** — [Kanza et al. 2017](https://jcheminf.biomedcentral.com/track/pdf/10.1186/s13321-017-0221-3)
- Benchling lets inventory tables be created and filled inside a notebook entry, which merges capture with structured records. **[secondary/vendor]** — [DTU Benchling guide](https://biosustain.github.io/benchling-resources/guides/introduction.html)

### Inferences
- **Quick capture** fits when the scientist is gloved, at a hood or cabinet, timing steps, or away from the desk PC. It needs large targets, one action per capture (note, photo, timer, sample ID, deviation flag), automatic timestamps, and no layout management. Voice is a candidate input but needs vocabulary configurable per lab.
- The **full workbench** fits desk work: analysis, reconciling captured entries, running checks, reviewing provenance.
- Captured items should **flow into the workbench as unreconciled entries**, for example as a Problems/Checks item such as "5 bench notes not yet linked to an experiment". The desk session can then resolve them. This links section 5 to section 3.
- Bench screens next to instruments are viewed from a distance, so a large-type, high-contrast "glance mode" is plausible. This is unsupported by evidence I found (see Gaps).

### Gaps
- I found **no peer-reviewed study of tablets, large-type modes or touch at the bench** in 2014–2026 in this session. Older CSCW work on hybrid paper and digital lab notebooks (Tabard, Mackay et al., about 2008) was not retrieved.
- I found no quantitative data on how often scientists switch between bench and desk, or how long they spend at each.

---

## 6. Accessibility and internationalisation in scientific tools

### Takeaway
Encoding status by colour alone is a documented problem. About 8% of men and 0.5% of women have a colour-vision deficiency, and red–green and rainbow schemes remain common in science. Notebook interfaces and their outputs are largely inaccessible to blind and low-vision users. Several scientific tools encode status mainly by colour (KNIME lights, Origin locks), though some add glyphs.

### Cited Findings
- "0.5% of women and 8% of men worldwide are estimated to have a form of colour vision deficiency." Colour maps that are uneven or unreadable to people with colour-vision deficiency, such as rainbow and red–green, remain widespread. Reviewers' suggestions to change colours are "often rebutted, misunderstood, or ignored." **[peer-reviewed]** — [Crameri, Shephard & Heron 2020, Nat Commun (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC7595127)
- An analysis of 100,000 Jupyter notebooks found barriers in three areas: the interfaces themselves, the way data is presented, and library outputs that are not accessible. The authors recommend the "percent format" for editing code with a screen reader. **[peer-reviewed, ASSETS 2023]** — [Potluri et al. 2023 (arXiv)](https://arxiv.org/abs/2308.03241v1); [artifact repo](https://github.com/make4all/notebooka11y)
- **Colour-only status in existing tools.**
  - KNIME uses a red, yellow and green light, and adds an error sign for failures. **[vendor docs]** — [KNIME Workbench Guide](https://docs.knime.com/2020-07/analytics_platform_workbench_guide/index.html)
  - Origin's green, yellow and red locks can be recoloured. **[vendor docs]** — [Origin FAQ-354](https://docs.originlab.com/quick-help/change-lock-color/)
  - MATLAB underlines code in red, orange or blue, with message text on hover or Ctrl+M. **[vendor docs]** — [MATLAB Code Analyzer](https://www.mathworks.com/help/matlab/matlab_prog/check-code-for-errors-and-warnings.html)
- Control-room practice recommends redundant coding by shape, colour and text. **[secondary]** — [Hollifield (ISA)](https://www.isa.org/web/acom/article/the-high-performance-hmi)
- WCAG Success Criterion 1.4.1 "Use of Color" requires that colour not be the only visual means of conveying information. **[standard; URL from background knowledge, not fetched this session]** — [W3C Understanding SC 1.4.1](https://www.w3.org/WAI/WCAG21/Understanding/use-of-color.html)

### Inferences
- Every status in PULSE should pair a distinct **icon shape** with a **text label**: pass, fail, stale, running and disabled. Colour should only reinforce them. The same applies to the status bar and to badges.
- Problems/Checks entries should be plain text that a screen reader can read in full: severity word, object, message and action. They should not depend on icons or hover alone.
- Keyboard-first navigation (next and previous problem, jump to location, apply fix), as in MATLAB's click-to-next and Ctrl+M, serves both accessibility and expert speed.

### Gaps
- **Internationalisation**: I found no sources on i18n in scientific workbenches, such as localisation of units, decimal separators or right-to-left scripts in data tables. This is a real gap for a Polish-language user base.
- I found no data on how many scientists actually use screen readers or high-contrast modes in research tools.

---

## 7. Does the IDE metaphor fit research? Where does the analogy help, and where does it mislead?

### Takeaway
The evidence supports borrowing *some* IDE and software-engineering practices: version control, small incremental changes, automated reruns, provenance, and problem lists with navigation. Influential authors themselves warn against importing the full toolchain. "Good enough practices" (2017) deliberately omits branches, build tools, unit tests and continuous integration for typical researchers because they "overwhelm newcomers." The test-oracle problem means that a green build is weak evidence of scientific correctness. Vendors are betting on the IDE shell anyway: Positron forked VS Code, MATLAB R2025a moved to VS Code-like sidebars, and JupyterLab uses the term "Activity Bar."

### Cited Findings
- **Best practices (2014)** lists eight: write programs for people, not computers; let the computer do the work; make incremental changes; don't repeat yourself (or others); plan for mistakes; optimise only after it works; document design and purpose, not mechanics; and collaborate. **[peer-reviewed]** — [Wilson et al. 2014, PLoS Biol](https://journals.plos.org/plosbiology/article?id=10.1371/journal.pbio.1001745)
- **Good enough practices (2017)** covers six areas: data management, software, collaboration, project organisation, tracking changes, and manuscripts. **[peer-reviewed]** — [Wilson et al. 2017, PLoS Comput Biol](https://journals.plos.org/ploscompbiol/article?id=10.1371/journal.pcbi.1005510)
  - It is aimed at newcomers working alone or with a few collaborators on projects lasting "a few days to several months." A practice was included only if people keep using it: "there is no point in recommending something that people won't actually adopt."
  - "The best tools for tracking changes are the version control systems" (Git is named), but version control "can have a steep learning curve." A manual alternative is offered: a dated CHANGELOG and dated copies of the project.
  - It deliberately leaves out several practices:
    - **branches**, which add complexity;
    - **build tools**, where shell scripts suffice;
    - **unit tests**, which "usually aren't compelling for solo exploratory work";
    - **coverage and continuous integration**, which pay off mainly in large projects with many contributors;
    - code review and pair programming.

    The reason given is that such advice "is more likely to overwhelm newcomers rather than aid them."
- **Continuous analysis**: running analyses in Docker plus continuous integration, rerunning automatically whenever code or data change. Reviewers and readers can then verify reproducibility without rerunning anything manually, and the process gives an audit trail for data that cannot be shared. **[peer-reviewed]** — [Beaulieu-Jones & Greene 2017, Nat Biotechnol](https://www.nature.com/articles/nbt.3780); [continuous_analysis repo](https://greenelab.github.io/continuous_analysis)
- **The oracle problem**: scientific software often lacks a test oracle, which makes conventional testing hard. **[peer-reviewed]** — [Kanewala & Bieman 2014](https://arxiv.org/abs/1804.01954)
- Modern software engineering practices are "rarely employed" in computational science. Thirteen characteristics, rooted in scientific challenges, computing limits and scientific culture, explain the gap. **[peer-reviewed]** — [Johanson & Hasselbring 2018](https://eprints.soton.ac.uk/488709/)
- Exploratory programming (Kery and Myers) and the tension between exploration and explanation (Rule et al.) describe work whose goal cannot be specified in advance. Scientists version informally by copying and commenting out code. **[peer-reviewed]** — [Kery & Myers 2017](https://scispace.com/papers/exploring-exploratory-programming-cppsrw85aj); [Rule et al. 2018](https://par.nsf.gov/servlets/purl/10064423); [Variolite summary](https://hcii.cmu.edu/news/chi-preview-variolite-supporting-exploratory-programming-data-scientists)
- **Scientists do want some IDE features.** One data scientist copies notebook code into an IDE just to debug it: "Debugging is a horrible experience, copying the code over…". Deployment needs DevOps skills "outside the core skill set of data scientists." **[peer-reviewed]** — [Chattopadhyay et al. 2020](https://microsoft.com/en-us/research/uploads/prod/2020/03/chi20c-sub8173-cam-i16.pdf)
- **Vendor convergence on the IDE shell.**
  - Positron forked Code OSS because the extension API could not change the workbench. **[vendor docs]** — [Positron FAQ](https://positron.posit.co/faqs.html)
  - MATLAB R2025a added sidebars with Source Control, Test Browser and Code Issues. **[vendor docs]** — [MATLAB new desktop](https://www.mathworks.com/help/matlab/matlab_env/overview-of-new-desktop-layout.html)
  - JupyterLab's sidebar switcher is called the "Activity Bar." **[vendor docs]** — [JupyterLab interface](https://jupyterlab.readthedocs.io/en/stable/user/interface.html)
- A green status reports execution, not validity: KNIME's green light means "executed," and a user notes the data can still be wrong. **[vendor docs + opinion]** — [KNIME guide](https://docs.knime.com/2020-07/analytics_platform_workbench_guide/index.html); [KNIME forum](https://forum.knime.com/t/check-node/89494)

### Inferences
- **Where the analogy helps:**
  - a persistent Problems list with navigation and fixes;
  - reruns triggered by changes, which is what continuous analysis means for research;
  - history and provenance as "version control for the analysis" (Galaxy history, Prism Family);
  - a command palette and keyboard-first navigation for experts;
  - one integrated window instead of copying between a notebook and an IDE.
- **Where it misleads:**
  1. **"Green build = correct"**: the oracle problem means checks can verify process and consistency (units, missing values, staleness, provenance completeness) but rarely scientific truth. Checks should be labelled as such, for example "consistency checks passed," not "valid."
  2. **Branching and merging, and test suites**: the authors of "Good enough practices" explicitly advise against these for typical researchers.
  3. **Code-centric assumptions**: much of research consists of samples, instruments, protocols and manuscripts, which are not compiled artefacts.
  4. **Exploration produces deliberate mess**: an IDE that treats dead code or duplicates as "problems" would flag normal exploratory behaviour. Such items should be suppressed or kept at low severity.
- The IDE shell (activity bar, side views, tabs, panel, status bar) appears to be a reasonable container. The *semantics* of what counts as a "problem" and a "check" should come from research practice: reproducibility, provenance, data integrity and staleness. Lint-style code quality should not drive them.

### Gaps
- I found **no controlled study comparing an IDE-like layout with alternative layouts for scientists** on task performance or learning cost.
- No published usability evaluation of Positron or MATLAB's new desktop was found, only vendor documentation and scattered user complaints.
- Essays that frame "science as software" or "Git for science" explicitly were not retrieved beyond the papers cited. Opinion pieces such as Joel Grus's "I don't like notebooks" talk (2018) were not fetched.
