# Contributing to FerrumOS

Start with the [contributor README](./docs/greenlights/objectif_complementaire_1/deliverables/README.md) to set up FerrumOS and run the tests. Follow the [contribution guide](./docs/greenlights/objectif_complementaire_1/deliverables/CONTRIBUTING.md) to propose and submit a change.

## Track work in GitHub Projects

1. Find or open a FerrumOS issue describing the task and its acceptance criteria. Add it to the team's Project and set **Status** to **In Progress** when work starts. External contributors can ask a maintainer to add the issue.
2. Target `main` and link each issue in the PR's **Development** panel or use one closing reference per issue in the description, for example `Closes #18`. A mention in a comment does not link a task for closure.
3. The [Project status workflow](./.github/workflows/project-status.yml) checks the active items for this repository. Fix any missing link, archived item or incorrect status, then rerun the check. Editing the PR description also starts a check.
4. Ask a team member to approve the final revision. On merge, the workflow checks the approval, validates the entire task list, and moves each remaining **In Progress** item to **Done**. Closing a PR without merging leaves its tasks alone. If GitHub interrupts an update, rerun the merge job after correcting the error. It skips completed items and verifies each write.

### Maintainer setup

In **Settings → Secrets and variables → Actions**, set the repository variable `PROJECT_URL` to the canonical project URL without a view or query string. Set the Actions secret `PROJECT_TOKEN` to a credential that can read this repository's issues and pull requests and read and write the target Project. The repository's default token cannot access Projects. Keep the token out of the repository, issue text and logs. [GitHub's Projects automation guide](https://docs.github.com/en/issues/planning-and-tracking-with-projects/automating-your-project/automating-projects-using-actions)

The board needs a single-select field named `Status` with `In Progress` and `Done` options. Capitalization of the option names is flexible. Review any built-in automatic completion rule on the board if it could mark tasks done before approval.

The workflow runs trusted base code on `pull_request_target` and ignores the Epitech mirror. It reports a configuration error if either setting is missing. To test its transition rules locally, run `python -m unittest discover -s .github/scripts -p test_project_status.py`. Check the first approved merge in Actions and compare its linked issue statuses with the board.
