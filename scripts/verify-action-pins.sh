#!/usr/bin/env bash
set -euo pipefail

workflow_files=(.github/workflows/*.yml)
if [[ ! -e "${workflow_files[0]}" ]]; then
  echo "No workflow YAML files found."
  exit 0
fi

failed=0
while IFS= read -r line; do
  action_ref="$(sed -E 's/^[[:space:]]*(-[[:space:]]*)?uses:[[:space:]]*([^[:space:]]+).*/\2/' <<< "$line")"
  [[ "$action_ref" == ./* ]] && continue

  if [[ "$action_ref" != *@* ]]; then
    echo "::error::Unpinned GitHub Action: $action_ref"
    failed=1
    continue
  fi

  sha="${action_ref##*@}"
  if [[ ! "$sha" =~ ^[0-9a-fA-F]{40}$ ]]; then
    echo "::error::GitHub Action must be pinned to a full 40-character commit SHA: $action_ref"
    failed=1
  fi
done < <(grep -hE '^[[:space:]]*(-[[:space:]]*)?uses:' "${workflow_files[@]}" || true)

exit "$failed"
