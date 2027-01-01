# AGENTS.md

- What this is and how to use it: [README.md](README.md).
- How to work here (changes, rules, releases, conventions): [CONTRIBUTING.md](CONTRIBUTING.md). It applies to agents as
  much as to people.
- Commands: run `just help` first. Run `just check` and see it pass before every push (the pre-push hook enforces it);
  never push to find out whether CI passes.
- Decisions: before changing a file, run `just adr-list <path>` and read the summaries of the records that apply
  ([`docs/adrs/`](docs/adrs/)). Read the rest of a record only when you need it.
- Adding or changing a rule: follow "Adding a rule" in [CONTRIBUTING.md](CONTRIBUTING.md#adding-a-rule), in that order.
- Finishing a change: leave its last task unticked; the archive pull request ticks it (see "How a change is made" in
  CONTRIBUTING).
- Commits and pull requests: no AI attribution lines (no `Co-Authored-By` for an agent, no "Generated with" footer, no
  session links). `.claude/settings.json` turns Claude Code's off; other tools, leave them out by hand.
- Planned work: [`openspec/changes/`](openspec/changes/); current behaviour: [`openspec/specs/`](openspec/specs/).
