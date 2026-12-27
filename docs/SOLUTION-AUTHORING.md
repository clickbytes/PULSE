# Structured solution authoring

**Status: current** · checked against the code 2026-12-27

In Setup, choose **Single research**, **Group**, or **Edit structure** on
an existing raw description. The form supports stable display-name edits,
new repositories, shared sources, sibling studies and grouping. Use
**Review structure** to inspect the portable draft and optionally assign
local sources, **Use in JSON editor** to continue editing advanced fields,
or **Discard form edits** to return to the prior view. [Form](../ui/src/solution/authoring.rs) ·
[Preview and creation](../ui/src/solution/wizard.rs) · [Visual checks](WIZARD-VISUAL.md) ·
[Product](PRODUCT.md) · [Wizard](../ui/src/solution/controls.rs) ·
[Manifest contract](../src/solution/manifest.rs)

## Draft controls

Keep the template’s generated lab, solution, and initial study identifiers
stable throughout one draft. Changing a displayed name should leave its ID
and scoped document keys intact. Starting a new template is a deliberate new
draft. Form entry may be incomplete while the author is typing. Structure
preview and creation require the final existing manifest validation.

| Action | Portable change | Local mapping consequence |
|---|---|---|
| Add a secondary repository | Enter a unique repository ID and display name, then attach it to the chosen study with a role and root. | It starts unmapped. The operator separately supplies a Folder or Git source if they want a live preview. |
| Add a second study | Add a study with its own stable ID and exactly one Main binding. When the draft has a single root study, introduce a Group entry containing both studies. Preserve the existing study and bindings. For an existing supported group, add the sibling under the chosen group. | A new repository starts unmapped. Choosing an existing repository uses that repository’s one draft mapping, reviewed together with all of its study bindings. |
| Share an existing source | Add a binding to the existing repository ID in the other study. The role and root belong to that study’s binding. | For each mapped repository, show every affected study and root before applying. Expanding a root or adding a binding can change the captured file inventory even when the bytes on disk stay the same. |

Use the same binding row for Main and secondary sources. The row chooses a
declared repository, a role, and a root. The user can choose the whole
repository with the literal `.` or enter a slash-separated path relative to
that repository. Keep bold labels and validation messages tied to the
selected study and row so a keyboard user can distinguish a rejected root
from an unmapped source. Keep repository paths and providers in the local
mapping editor. A filesystem path is never a repository identity or
portable root.

The typed draft applies each completed form edit to a candidate manifest
and keeps it only after validation. Grouping can wrap the current entry
or insert a group on one exact parent-child edge while preserving other
parents of a shared child. Binding removal is explicit and fails if it
would remove the sole Main binding or invalidate a declared experiment.
An unused repository can be removed explicitly. Its staged local mapping
is discarded, so adding the same ID again starts unmapped. Bound repository
deletion, study deletion and arbitrary tree rewiring remain advanced JSON
operations. [Draft model](../ui/src/solution/authoring/model.rs)

## Use the existing validation

- The portable format is version 1 and framework
  `research-boilerplate`. Lab, solution, repository, node and experiment
  identifiers use ASCII letters, digits, dot, underscore and hyphen.
  The empty string, `.` and `..` are excluded. Node and repository IDs
  are unique within their respective lists. Display names must contain
  non-whitespace text.
- Every research node requires exactly one Main binding. A group has
  children and carries no bindings. Entry and child IDs must resolve,
  children may not repeat within one node, and the graph must be reachable
  and acyclic. The contract can represent structures beyond the first
  wizard’s sibling action. Keep imported structure intact.
- A binding must refer to a declared repository. Apart from the whole-root
  marker, root components must be nonempty and may not end in a dot or
  space. The validator rejects `.git` components, backslashes, colons, NUL,
  and control characters. Keep the entered root spelling for exact
  matching. Overlap detection case-folds roots for portability.
- Within one study and repository, an identical role and root is a
  conflict. Main and Records roots also conflict whenever their paths
  overlap, including whole-root coverage. Different studies may share the
  same repository, role, and root. Apply the rules from
  `Manifest::validate` rather than a second independent validator.

When two studies share a repository, scoped document keys still include the
study, repository and exact path. Identical claim aliases in different
studies therefore stay separate. Equal aliases inside one study can occur
under disjoint bindings and remain ambiguous in alias lookup. Reusing the
same measurement artifact preserves its single repository/path identity
and can show provenance to both consumers. The wizard supplies no
assessment or permission to transfer that artifact elsewhere.
[Keys and projection](../src/solution/projection.rs) · [Relationships](../src/solution/relations.rs)

## Preview, creation and mappings

Keep the draft independent of the currently displayed workspace. Structure
preview validates the portable JSON without opening source folders. A
separate live preview uses only the draft’s explicitly supplied mappings.
Unmapped or unavailable sources remain labeled while the manifest itself
can still be valid. Folder reads scope real files to declared bindings.
Git reads committed objects at the selected repository root. Applying
changed mappings is an explicit action.

The raw editor can preview a changed description with no source mappings.
For byte-identical input it can use the current editable mapping.
**Create file** saves only the validated portable description at a new path.
**Open created solution** checks the canonical destination and those exact
bytes before reading the reviewed mappings. An unrelated copy receives no
implicit mappings. Canceling a new template restores the suspended workspace
and its active pin. A failed create leaves the draft available.
Exporting a mapping file would be a separate explicit operation.
[Wizard and Apply mappings](../ui/src/solution/controls.rs) ·
[Open and refresh](../ui/src/solution/mod.rs) · [Create-new helper](../src/solution/mod.rs)

When adopting existing JSON into the form, parse the complete manifest.
Unknown portable fields are rejected by the current contract. Keep the
original raw text and show the parser error if adoption fails. A successful
structured edit should preserve every known field outside the edits, such
as widget choices, grouping, and the declared experiments and their
lineage. Avoid a silent rewrite or implicit ID change. Markdown front
matter has a separate policy and is untouched by this form.
[Decisions D04 and D15](DECISIONS.md) · [Experiment declaration](../src/solution/experiment.rs)

An existing experiment names its study and repository. Its safe relative
JSON and CSV paths must both fall under one Data binding for that study.
Removing a relevant repository or changing its role/root must surface that
failed experiment validation. Sharing the same Data repository with a
second study does not copy an experiment declaration or establish that a
new run occurred. The form does not rewrite rule manifests, CSV, claim
Markdown, Git settings, or source repositories.

## Acceptance gate

1. Start a blank template, add a second sibling study and one secondary
   repository, and share a Data binding. Preview without touching the
   filesystem. Create a new manifest and reopen it with the reviewed
   mappings. Verify the initial study ID and exact record keys survive.
2. Refuse missing Main, duplicate IDs, unsafe and overlapping roots,
   unreachable or cyclic nodes, and duplicate widgets through the same
   validator as raw JSON. Allow independent studies to reuse a root and
   allow valid disjoint record roots within one study.
3. Use a mapped shared artifact and duplicated claim aliases in disposable
   folders. Verify distinct scoped document destinations, one linked
   measurement identity and visible ambiguity within a study. Remove a
   source and keep the portable draft valid with unavailable input.
4. Open a valid annotated experiment manifest, edit a supported secondary
   binding, and preserve the experiment and lineage note. Change the
   experiment’s bound root so one artifact falls outside it and require
   validation to refuse creation. A manifest with an unknown field remains
   in the raw editor with its original bytes.
5. Confirm that existing destinations are preserved and that a second
   file origin with the same portable IDs receives no implicit map, visit,
   bookmark, or startup approval. Keep the form and focus on a rejected
   row and provide keyboard progress through preview, create and source
   mapping at a narrow and wide viewport.
