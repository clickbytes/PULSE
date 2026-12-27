# Saved research pins

**Status: current** · checked against the code 2026-12-27

A saved pin is a local bookmark to an existing solution receipt. It selects a
research study, a scoped document with an optional stable sample ID, or an exact
experiment, view, and sample. The bookmark can select a different item from
the selection originally recorded in the receipt. Reopening retains the
receipt’s original selection and supplies the bookmark’s selector separately
for navigation. Two revisions of the same scoped document can coexist.

The versioned bookmark stores one absolute receipt locator, the SHA-256 digest
of the receipt file bytes, the lab and solution IDs, the manifest hash, the
selector, and a digest identifying the selected revision. A study digest
covers its captured repository revisions. A document digest covers its
captured revision and file stamp, plus the measurement revision and stamp when
a sample is selected. An experiment digest covers the exact typed artifact
and view selection. The bookmark stores no source bytes, database reference,
actor text, or source mapping. It validates field size and identity on load.

The restore operation hashes and validates the receipt bytes before using its
mapping, then replays that same verified receipt. Retained folder sources use
the receipt’s sibling archive and verify captured file stamps. Unretained and
Git sources require a mapping associated with the exact manifest hash and
still need to match their captured revisions. A selected study requires its
bound sources. Text-only document pins can reopen when an unused measurement
source is unavailable.

The receipt locator is exact. A moved or missing receipt leaves the bookmark
available for inspection with an unavailable status. A replacement with
different bytes, a map for another manifest, a missing archive input, and a
changed source have distinct explanations. Source lookups use scoped keys and
stable sample IDs. The restore operation does not search for a different file
or substitute a similarly named study, alias, or sample.

The core supports capture from a saved receipt and capture from an already
displayed selection. For the latter, the receipt must match the displayed
manifest, captured inventories and unavailable repository set. The caller
chooses when to serialize bookmarks and when to supply a manifest-specific
mapping. Ordinary solution opening and receipt comparison remain independent
of bookmarks.

The Windows tests reopen serialized bookmarks in a second process, including
an available historical revision and a moved receipt. Additional fixtures
exercise archive edits, changed unretained inputs, experiment filtering,
mapping scope, and malformed or tampered bookmark identities. All modified
files are scratch copies.

## In the window

Select a study, a document, or a visible sample. Open **Setup → History**. In the live workspace save a new snapshot or enter an existing matching receipt, then choose **Pin selection**. On a historical view this action uses the open receipt. Retain folder bytes when later offline access matters. A filtered-out experiment sample needs a view in which the selected ID is present.

**Setup → Pinned revisions** lists bookmarks in the local window state. It is also available on the empty solution screen. The short revision and list position distinguish actions, including multiple locators for the same revision. Opening starts from the pin’s selector even if the original snapshot had another sample selected. **F5** checks the same receipt and sources while preserving the navigation made since opening the pin. A changed receipt or unavailable selection leaves the current view intact. Unknown bookmark versions remain in preferences without an open action.

Select the same document key and optional sample to enable **Compare pin** against its recorded revision. This command verifies the pin before calculating the comparison. The ordinary snapshot file field remains independent. **Unpin** and **Confirm unpin** remove only the bookmark. The original snapshot and any retained archive remain on disk. List persistence requires window state saving. [Window tests](../ui/src/solution/bookmarks/tests.rs) · [Independent review](PIN-REVIEW.md)
