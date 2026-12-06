#!/usr/bin/env bash
set -euo pipefail

REPO="${1:-samuraisatoshi/homebrew-tap}"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
TEMPLATE_DIR="${SCRIPT_DIR}/tap-template"
BRANCH="chore/bootstrap-governance"

if [[ ! "${REPO}" =~ ^[A-Za-z0-9._-]+/[A-Za-z0-9._-]+$ ]] || [[ "${REPO}" == *".."* ]]; then
  echo "ERROR: invalid repository '${REPO}'." >&2
  exit 1
fi

WORK_DIR="$(mktemp -d "${TMPDIR:-/tmp}/tap-gov.XXXXXX")"
trap 'rm -rf "${WORK_DIR}"' EXIT

gh repo clone "${REPO}" "${WORK_DIR}/repo" -- --depth=1
cd "${WORK_DIR}/repo"
git checkout -b "${BRANCH}"

mkdir -p .github/workflows
cp -- "${TEMPLATE_DIR}/.github/workflows/ci.yml" .github/workflows/ci.yml
cp -- "${TEMPLATE_DIR}/.github/CODEOWNERS" .github/CODEOWNERS
cp -- "${TEMPLATE_DIR}/.github/PULL_REQUEST_TEMPLATE.md" .github/PULL_REQUEST_TEMPLATE.md
cp -- "${TEMPLATE_DIR}/SECURITY.md" SECURITY.md
cp -- "${TEMPLATE_DIR}/CONTRIBUTING.md" CONTRIBUTING.md
cp -- "${TEMPLATE_DIR}/README.md" README.md

git add .github/workflows/ci.yml .github/CODEOWNERS .github/PULL_REQUEST_TEMPLATE.md SECURITY.md CONTRIBUTING.md README.md
if git diff --cached --quiet; then
  echo "Governance files are already up to date in ${REPO}."
  exit 0
fi

git commit -m "chore(governance): add formula audit CI, CODEOWNERS, and security policy"
git push -u origin "${BRANCH}" --force

PR_URL="$(gh pr list --repo "${REPO}" --head "${BRANCH}" --base main --json url --jq '.[0].url // empty')"
if [[ -z "${PR_URL}" ]]; then
  PR_URL="$(gh pr create \
    --repo "${REPO}" \
    --base main \
    --head "${BRANCH}" \
    --title "chore(governance): add formula audit CI, CODEOWNERS, and security policy" \
    --body "Bootstraps protected-main governance, \`audit-formulas\` CI check, \`CODEOWNERS\`, and \`SECURITY.md\` matching \`samuraisatoshi/tlc-rs\`.")"
  echo "Opened PR: ${PR_URL}"
else
  echo "Updated existing PR: ${PR_URL}"
fi
gh pr merge "${PR_URL}" --repo "${REPO}" --squash --auto --delete-branch
echo "Enabled Squash Auto-Merge on ${PR_URL} once 'audit-formulas' passes."
