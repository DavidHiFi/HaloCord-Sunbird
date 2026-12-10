# Agent rules for this repo

Read this before changing anything here. The owner's global rules still apply on top.

## First run after "Use this template"

1. Replace every `<...>` and `REPO` in `README.md` and `CONTRIBUTING.md`, then delete their
   template comments.
2. Pick the license (see the `github-repo-standard` skill). MIT is in place by default.
3. Fill in the "This repo" section below and delete this list.

## This repo

- What it is: <one line>
- Build: <command>
- Check before every push: <command>
- Release asset: <file name and how it is built>

## How changes land

- Every job gets its own branch: `<type>/<short-name>` (`fix/`, `feat/`, `docs/`, `chore/`).
- Small commits with plain messages. Author `DavidHiFi <106938608+DavidHiFi@users.noreply.github.com>`. Agents go only in `Co-authored-by` lines.
- When the check passes, merge the branch into `main`, push, and delete the branch. No asking.
  If this repo says it takes pull requests, open one and merge it yourself once checks are green.
- Never force-push `main`. Never commit secrets, tokens, `.env` files or personal paths.
- At the end of a job, ask the owner once: "Cut a release?" If yes, bump the version, tag
  `vX.Y.Z`, build the asset, and publish the release with plain notes of what changed since
  the last one.
- Every release gets SHA-256 checksums and VirusTotal results by itself:
  `.github/workflows/release-scan.yml` runs when it is published and needs the `VT_API_KEY`
  repo secret (see the `github-repo-standard` skill). Check the run went green and the release
  notes show the "Checksums and VirusTotal" table. Run it by hand with
  `gh workflow run release-scan.yml -f tag=vX.Y.Z`.
- Keep the Discord join button in the README header. It is the owner's community server.
- This repo is fully open source: the whole source and a LICENSE, nothing held back.

## Going public

Only after the owner says yes. Then, in the same turn:

1. Set the `VT_API_KEY` secret if it is missing, then add the `Protect default branch` ruleset (no delete, no force push). The command is in the
   `github-repo-standard` skill.
2. Fill the contributors block in the README Credits with the real people and agents.
3. Run the skill's `check.py` on the repo and fix every FAIL before flipping it public.
