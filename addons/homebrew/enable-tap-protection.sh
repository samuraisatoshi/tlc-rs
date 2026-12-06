#!/usr/bin/env bash
set -euo pipefail

REPO="${1:-samuraisatoshi/homebrew-tap}"
CHECK_CONTEXT="audit-formulas"

if [[ ! "${REPO}" =~ ^[A-Za-z0-9._-]+/[A-Za-z0-9._-]+$ ]] || [[ "${REPO}" == *".."* ]]; then
  echo "ERROR: invalid repository '${REPO}'." >&2
  exit 1
fi

echo "[1/6] Checking repository visibility for ${REPO}..."
VISIBILITY="$(gh api "repos/${REPO}" --jq .visibility)"
if [[ "${VISIBILITY}" != "public" ]]; then
  echo "ERROR: ${REPO} is currently '${VISIBILITY}'. Switch visibility to 'public' first." >&2
  exit 1
fi

echo "[2/6] Enforcing Squash-only merges, Auto-Merge, and head-branch cleanup..."
gh api -X PATCH "repos/${REPO}" \
  -F allow_squash_merge=true \
  -F allow_merge_commit=false \
  -F allow_rebase_merge=false \
  -F allow_auto_merge=true \
  -F delete_branch_on_merge=true \
  -f squash_merge_commit_title=PR_TITLE \
  -f squash_merge_commit_message=PR_BODY >/dev/null

echo "[3/6] Enabling Secret Scanning and Push Protection..."
gh api -X PATCH "repos/${REPO}" --input - <<'JSON' >/dev/null || echo "  Notice: secret_scanning setting managed at account level or unavailable."
{
  "security_and_analysis": {
    "secret_scanning": { "status": "enabled" },
    "secret_scanning_push_protection": { "status": "enabled" }
  }
}
JSON

echo "[4/6] Enabling Private Vulnerability Reporting and Dependabot alerts..."
gh api -X PUT "repos/${REPO}/private-vulnerability-reporting" >/dev/null || true
gh api -X PUT "repos/${REPO}/vulnerability-alerts" >/dev/null || true
gh api -X PUT "repos/${REPO}/automated-security-fixes" >/dev/null || true

echo "[5/6] Restricting default GitHub Actions token to read-only..."
gh api -X PUT "repos/${REPO}/actions/permissions/workflow" \
  -f default_workflow_permissions=read \
  -F can_approve_pull_request_reviews=false >/dev/null

upsert_ruleset() {
  local name="$1"
  local payload="$2"
  local existing_id
  existing_id="$(gh api "repos/${REPO}/rulesets" --jq ".[] | select(.name == \"${name}\") | .id" | head -n 1 || true)"
  if [[ -n "${existing_id}" ]]; then
    echo "  Updating existing ruleset '${name}' (id=${existing_id})..."
    gh api -X PUT "repos/${REPO}/rulesets/${existing_id}" --input - <<<"${payload}" >/dev/null
  else
    echo "  Creating ruleset '${name}'..."
    gh api -X POST "repos/${REPO}/rulesets" --input - <<<"${payload}" >/dev/null
  fi
}

echo "[6/6] Applying two-layer main branch rulesets..."

RULESET_MANDATORY_PR_CI="$(cat <<JSON
{
  "name": "main-mandatory-pr-and-ci",
  "target": "branch",
  "enforcement": "active",
  "bypass_actors": [],
  "conditions": {
    "ref_name": {
      "include": ["refs/heads/main"],
      "exclude": []
    }
  },
  "rules": [
    { "type": "deletion" },
    { "type": "non_fast_forward" },
    { "type": "required_linear_history" },
    {
      "type": "pull_request",
      "parameters": {
        "required_approving_review_count": 0,
        "dismiss_stale_reviews_on_push": true,
        "require_code_owner_review": false,
        "require_last_push_approval": false,
        "required_review_thread_resolution": true
      }
    },
    {
      "type": "required_status_checks",
      "parameters": {
        "strict_required_status_checks_policy": true,
        "do_not_enforce_on_create": false,
        "required_status_checks": [
          { "context": "${CHECK_CONTEXT}" }
        ]
      }
    }
  ]
}
JSON
)"

RULESET_CODEOWNER_APPROVAL="$(cat <<'JSON'
{
  "name": "main-codeowner-approval",
  "target": "branch",
  "enforcement": "active",
  "bypass_actors": [
    {
      "actor_id": 5,
      "actor_type": "RepositoryRole",
      "bypass_mode": "pull_request"
    }
  ],
  "conditions": {
    "ref_name": {
      "include": ["refs/heads/main"],
      "exclude": []
    }
  },
  "rules": [
    {
      "type": "pull_request",
      "parameters": {
        "required_approving_review_count": 1,
        "dismiss_stale_reviews_on_push": true,
        "require_code_owner_review": true,
        "require_last_push_approval": true,
        "required_review_thread_resolution": true,
        "allowed_merge_methods": ["squash"]
      }
    }
  ]
}
JSON
)"

upsert_ruleset "main-mandatory-pr-and-ci" "${RULESET_MANDATORY_PR_CI}"
upsert_ruleset "main-codeowner-approval" "${RULESET_CODEOWNER_APPROVAL}"

echo "SUCCESS: '${REPO}' security posture and main branch rulesets are active."
gh api "repos/${REPO}/rulesets" --jq '.[] | {id, name, enforcement}'
