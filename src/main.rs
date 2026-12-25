//! `pulse` command line. Commands print JSON.
use pulse::git::{Error, Git, Result};
use pulse::state::State;
use pulse::{
    formats, inputs, pins, record, registry, relations, rules, since, timeline, workspace,
};
use serde_json::Value;
mod verify_cli;

const USAGE: &str = "pulse <command> [options]

  solution check <file>                           validate a research solution offline
  solution draft <file> --input JSON [--map FILE] [(--select KEY | --experiment ID --view NAME) --sample ID] [--out NEW.md --confirm DIGEST]
  verify queue DB --receipt FILE [--map FILE] --actor NAME --id ID
  verify list DB
  verify evidence DB --task TASK --attempt ATTEMPT --receipt FILE [--store STORE_ID]
  verify inbox DB --manifest FILE --map FILE [--study ID] [--status work|decision|blocked|recorded] [--offset N] [--limit N]
  verify migrate DB
  verify candidate DB --task TASK --attempt ATTEMPT
  verify challenges DB --lab LAB --solution SOLUTION [--since FILE [--offset N] [--limit N]]
  verify history DB --lab LAB --solution SOLUTION [--through N]
  verify editorial DB --id COMMAND --action JSON (--manifest FILE --map FILE | --lab LAB --solution SOLUTION)
  verify handoff DB --manifest FILE --map FILE --id COMMAND --action JSON
  verify receive DB --manifest FILE --map FILE --id HANDOFF --recipient STUDY
  verify audit DB --id HANDOFF
  verify run|retry|propose|accept|dismiss DB --id ID --task TASK --attempt ATTEMPT
         [--actor NAME] [--finding FINDING --reason TEXT]
         [--reviewed raw_data,analysis,interpretation] [--meaning reviewed|approved|authored]
         [--result no_issues_found|issues_found] [--issue TEXT]
  solution path <file> --map FILE --select FROM --to TO [--direction outgoing|incoming|both] [--kind LIST] [--max-depth N] [--max-nodes N] [--max-edges N] [--journal FILE --at SEQUENCE]
  solution lineage <file> [--map FILE] [--replay] --experiment ID [--view NAME [--against NAME]]
  solution history <file> [--map FILE] [--replay] --experiment ID [--run RUN-ID]
  solution neighbors <file> --map FILE --select KEY [--offset N] [--limit N] [--journal FILE --at SEQUENCE]
  solution capture <file> --map FILE --state FILE --experiment ID --view NAME --sample ID [--keep]
  solution diff <file> --map FILE --state SNAPSHOT --select KEY [--sample ID] [--prior-map FILE]
  solution reviews <file> --journal FILE --at SEQUENCE [--through SEQUENCE]
  solution inspect|reopen <file> [--map FILE]
  solution compare <file> --map FILE --state SNAPSHOT
  solution capture <file> --map FILE --state FILE [--keep] [--select KEY] [--sample ID]
  workspace <root> [--no-status] [--inbox]        every submodule against the commit the workspace pins;
                                                  --inbox adds what waits for a decision in each
  formats  <repo> [--rev REV]                     which record formats the repository uses
  scan     <repo> [--rev REV]                     record counts, identity checks, malformed records
  relations <repo> [--rev REV]                    declared relations and Markdown mentions between records
  registry <repo> [--rev REV] [--history]         TOML claim registry: counts, or status transitions over history
  inbox    <repo> [--rev REV]                     records awaiting a decision (open or proposed), with unsettled blockers
  retro    <repo> <ID> --rev THEN [--now REV]     the record as it stood at THEN, and what a later revision corrected
  evidence <repo> <ID> [--rev REV]                declared support of a record, who else rests on the same support
  claim    <repo> <ID> [--rev REV]                status history, first tag and statement edits of a claim
  edits    <repo> [--rev REV]                     draft and post-release statement edits of all claims
  pins     <consumer> <source> --source-name N    verify a consumer's pinned inputs against a source repository
           [--consumer-rev R] [--source-rev R] [--file PATH]
  inputs   <repo> [--rev REV] [--file PATH]       declared external inputs and whether they are available
  since    <repo> <from-rev> [--rev REV]          changes between two revisions
  eval     <fixture-dir> [--manifest NAME]        evaluate a fixture with its declared rule (never reads expected.json)
  sample   <fixture-dir> <view> <ID> [--manifest NAME]   one sample in one view; absent is explicit
  capture  <repo> <ID> [--rev REV] --state FILE   freeze a record at a commit (idempotent)
  reopen   <repo> <selection> --state FILE        show the frozen record; unavailable sources are reported
  compare  <repo> <selection> [--rev REV] --state FILE   frozen record against another revision
  visit    <repo> [--rev REV] [--advance] --state FILE   changes since the last visit; --advance moves the cursor
  replay   <repo> <commands.json> [--state FILE]  apply window commands headless; print the window state and its views

Revisions default to HEAD. Nothing is written to the repositories.";

fn opt(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn positional(args: &[String]) -> Vec<&String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if matches!(args[i].as_str(), "--advance" | "--history" | "--no-status") {
            i += 1;
        } else if args[i].starts_with("--") {
            i += 2;
        } else {
            out.push(&args[i]);
            i += 1;
        }
    }
    out
}

fn need<'a>(p: &[&'a String], n: usize) -> Result<&'a String> {
    p.get(n)
        .copied()
        .ok_or_else(|| Error(format!("missing argument\n\n{USAGE}")))
}

fn run(args: &[String]) -> Result<Value> {
    let (cmd, rest) = args.split_first().ok_or_else(|| Error(USAGE.into()))?;
    let pos = positional(rest);
    let rev = opt(rest, "--rev").unwrap_or_else(|| "HEAD".into());
    let repo = || Git::open(need(&pos, 0)?.as_str());
    let manifest = opt(rest, "--manifest").unwrap_or_else(|| "manifest.json".into());
    match cmd.as_str() {
        "solution" => pulse::solution::cli(rest),
        "verify" => verify_cli::run(rest),
        "eval" => rules::evaluate(std::path::Path::new(need(&pos, 0)?), &manifest),
        "sample" => rules::sample(
            std::path::Path::new(need(&pos, 0)?),
            &manifest,
            need(&pos, 1)?,
            need(&pos, 2)?,
        ),
        "workspace" => workspace::report_with(
            std::path::Path::new(need(&pos, 0)?),
            !rest.iter().any(|a| a == "--no-status"),
            rest.iter().any(|a| a == "--inbox"),
        ),
        "formats" => formats::detect(&repo()?, &rev),
        "scan" => Ok(record::load(&repo()?, &rev)?.summary()),
        "relations" => {
            let snap = record::load(&repo()?, &rev)?;
            let mut g = relations::graph(&snap);
            g["cites"] = relations::cites(&snap);
            Ok(g)
        }
        "registry" if rest.iter().any(|a| a == "--history") => registry::history(&repo()?, &rev),
        "registry" => registry::summary(&repo()?, &rev),
        "evidence" => pulse::evidence::evidence(&repo()?, &rev, need(&pos, 1)?),
        "inbox" => pulse::inbox::inbox(&repo()?, &rev),
        "retro" => pulse::retro::retrospect(
            &repo()?,
            need(&pos, 1)?,
            &rev,
            &opt(rest, "--now").unwrap_or_else(|| "HEAD".into()),
        ),
        "claim" => timeline::claim_report(&repo()?, &rev, need(&pos, 1)?),
        "edits" => timeline::all_statement_edits(&repo()?, &rev),
        "pins" => {
            let source = Git::open(need(&pos, 1)?.as_str())?;
            let name = opt(rest, "--source-name")
                .ok_or_else(|| Error("--source-name is required".into()))?;
            let file = opt(rest, "--file").unwrap_or_else(|| "src/data/data.js".into());
            let (crev, srev) = (
                opt(rest, "--consumer-rev").unwrap_or(rev.clone()),
                opt(rest, "--source-rev").unwrap_or("HEAD".into()),
            );
            pins::check(&repo()?, &crev, &file, &source, &name, &srev)
        }
        "inputs" => inputs::check(
            &repo()?,
            &rev,
            &opt(rest, "--file").unwrap_or_else(|| "data/inputs.tsv".into()),
        ),
        "since" => since::changes(&repo()?, need(&pos, 1)?, &rev),
        "capture" | "reopen" | "compare" | "visit" => {
            let mut st = State::open(
                opt(rest, "--state").ok_or_else(|| Error("--state FILE is required".into()))?,
            )?;
            let git = repo()?;
            match cmd.as_str() {
                "capture" => st.capture(&git, need(&pos, 1)?, &rev),
                "reopen" => st.reopen(&git, need(&pos, 1)?),
                "compare" => st.compare(&git, need(&pos, 1)?, &rev),
                _ => st.visit(&git, &rev, rest.iter().any(|a| a == "--advance")),
            }
        }
        "replay" => {
            let session = pulse::view::Session::open(std::path::Path::new(need(&pos, 0)?))?;
            let text = std::fs::read_to_string(need(&pos, 1)?)?;
            let commands: Vec<pulse::command::Command> = serde_json::from_str(&text)
                .map_err(|e| Error(format!("commands file is not a JSON list of commands: {e}")))?;
            let mut st = match opt(rest, "--state") {
                Some(f) => Some(State::open(f)?),
                None => None,
            };
            let ui = match &st {
                Some(s) => pulse::view::UiState::from_value(s.ui())?,
                None => pulse::view::UiState::default(),
            };
            pulse::command::replay(&session, ui, st.as_mut(), commands)
        }
        "-h" | "--help" | "help" => Err(Error(USAGE.into())),
        other => Err(Error(format!("unknown command {other}\n\n{USAGE}"))),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(v) => println!("{}", serde_json::to_string_pretty(&v).unwrap()),
        Err(e) => {
            eprintln!("pulse: {e}");
            std::process::exit(2);
        }
    }
}
