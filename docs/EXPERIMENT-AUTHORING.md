# Structured experiment authoring

**Status: current** · checked against the code 2026-12-27

A study author can use the solution wizard to declare an existing rule bundle
and add an authored question and protocol. The portable manifest stores the
association. The contract and CSV still supply the evaluated method, claim
wording, grid, sample identity and thresholds. Structure review can validate the
association without opening a repository. A later explicit live preview can
resolve and evaluate the artifacts through existing Folder or Git sources.
[Bundle contract](EXPERIMENTS.md) · [Wizard](SOLUTION-AUTHORING.md) ·
[Lineage](EXPERIMENT-LINEAGE.md)

## Study form

In Setup choose **Edit structure** (or a new template), then open **Experiments** on the selected research study. The paged list shows the
number of declarations and one exact experiment ID per row. **Add experiment**
opens one staged editor. A group's list shows declarations from its reachable
studies, with study name and ID on each row. It lists each exact experiment ID
once even when a group has shared descendants. Select the owning study to
edit a declaration.

| Control | Portable effect |
|---|---|
| Experiment ID | Enter once at creation. Reuse manifest validation for valid ID syntax and uniqueness across the whole solution. Show the owning study ID read-only. |
| Data repository | Choose from the selected study's Data bindings. List each repository once with its ID and all its eligible roots. A Main-only or Code-only repository cannot appear here. A repository with multiple roles remains eligible through its Data role. |
| Contract JSON and dataset CSV | Enter the exact repository-relative paths, with slash-separated spelling. Display the Data roots that cover both paths. A Data root is context for these paths. The current manifest format stores the repository and paths, with no separate root selector. |
| Question | An optional identified note with an exact ID and multiline text. |
| Protocol | An optional identified note with an exact ID, nonnegative integer revision and multiline description. Allow either note, both notes or neither. When both are absent omit the lineage object. |

The author can add a Data binding in the existing study form, including to a
repository already used by another study. **Add experiment** can show that
route when the study has no Data bindings. Avoid a combined binding mutation
inside the experiment editor. Keep one pending edit, retain rejected fields,
offer Apply and Discard, and return keyboard focus to the selected experiment
row or the add action. Show the annotated notes as authored rationale, separate
from the machine-readable contract.

**Edit notes** shows the existing experiment's stable ID, study, Data
repository and artifact paths alongside the editable question and protocol.
Source changes can be declared under a new ID or made explicitly in Advanced
JSON. The model appends a new typed declaration or patches only the exact
existing declaration's lineage field in a validated draft edit. Note edits
preserve the declaration order and optional history fields. Author-written
history remains in the raw editor. The wizard preserves the imported raw
bytes when the form is unchanged. Unknown fields rejected by the current
schema remain in the advanced editor with their original bytes and the parser
error.
[Experiment declaration](../src/solution/experiment.rs) ·
[Manifest validation](../src/solution/manifest.rs) ·
[History attachment](EXPERIMENT-HISTORY.md)

## Review

Open **Experiment declarations** under **Validated structure**. The paged
picker labels each result with the study name, exact study ID and experiment
ID. The selected row shows the repository ID, exact JSON and CSV paths and
every Data binding under that study whose root covers both. Two overlapping
Data roots can both be valid. If only separate roots cover the individual
files, the portable declaration is invalid. An imported history binding adds
its file path and digest, with the displayed roots covering all three files.
Open **Authored notes** to read the question and protocol. Selecting a review
row uses only the draft already in memory.

Keep the existing create-new and explicit live preview entry points. Structure
review proves ID, safe paths and Data binding constraints. At live preview the
existing evaluator verifies that the contract's dataset path resolves relative
to the contract directory to the exact declared CSV. It also checks expected
digests, contract version, supported rule, samples and preview availability.
The UI can distinguish a structurally valid but unavailable bundle. The
protocol description carries no authority to alter evaluation.
[Wizard review](../ui/src/solution/wizard.rs) ·
[Captured bundle read](../src/solution/experiment.rs)

Support any bundle accepted by the current contract v1 reader, including
`exp-v1` and `budget-v1`. The form needs no SEED aliases, grid defaults, expected
oracle, milestone IDs or synthetic-history controls. A scoped bundle has its
own lab, project, claim and dataset identity inside the contract. The solution
study and experiment IDs route to that exact bundle from the existing window.
Valid portable declarations can refer to an unmapped repository. Local paths,
provider settings and approvals stay in the separately reviewed mapping.

## Acceptance

1. At desktop and narrow width, use the keyboard to add a secondary repository,
   bind it as Data, add a new experiment with question and protocol notes, review
   structure on an unmapped source, and create a new manifest. No source path
   is read during form edit or structure review. Reopen using explicit mapping
   and see the exact declaration and authored notes. Check EN and PL labels,
   focus, rejection, discard, and review-row selection.
2. Use a disposable nested `budget-v1` contract and CSV with a new study and
   experiment ID. The form must route the exact bundle with no SEED assumptions.
   Demonstrate missing files, digest mismatch, and a contract-relative dataset
   mismatch as live input failures while the portable draft remains valid.
3. Reject duplicate experiment IDs across studies, a group as owner, invalid or
   absolute paths, separately bound roots without a common Data binding, and
   invalid notes or negative revisions. Exercise overlapping Data roots,
   multiple roles on one repository and shared descendants. Show the exact
   owning study with every applicable binding.
4. Adopt an existing history-enabled manifest and edit one note. Preserve all
   other declarations and optional history fields. Reopen a retained receipt
   with the original note after the new manifest is saved. Verify unchanged
   imported bytes, failed unknown-field adoption, no regenerated pins and no
   automatic local mappings for another file origin.

The targeted UI and model suite passed 12 tests on Windows. The new
keyboard cases exercised a 440-pixel form, rejected a path outside the
selected Data roots, repaired the declaration, and added both notes. A Polish
note edit preserved the full history-enabled manifest apart from the one
edited question. The structural picker switched between qualified SEED and
SYNAPSE declarations with no local mappings. A model test used a separate
nested budget bundle declaration. The focused run did not exercise native
window scaling or a saved-file round trip from the new form.

A separate [window round trip](../ui/src/solution/wizard/tests.rs) starts with Single research. It declares trial under a nested Data root, saves a new file, opens that file and checks the authored question, S002 at +4 ms, and the absence of the local root in the portable file. This test ran with egui_kittest on Windows.
