#!/usr/bin/env bash
# Emit non-enforcing compiler testing strategy advisory reports.

set -euo pipefail

script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)"
workspace_root="$(cd -- "${script_dir}/.." && pwd -P)"

readonly script_dir
readonly workspace_root
readonly crates_root="${workspace_root}/crates"
readonly rstest_case_regex='\#\[case(::([[:alnum:]_]+))?\('
readonly poor_rstest_name_regex='^(case|example|fixture|invalid|ok|one|success|test|valid)_?[0-9]*$'

usage() {
  cat << 'USAGE'
Usage: compiler-testing-advisory.sh <report> [options]

Reports:
  all              Run every custom advisory compiler testing report.
  rstest-names    Report anonymous or poorly named rstest cases.
  snapshot-churn  Report snapshot churn readiness or findings.

Options for rstest-names:
  --scope <parser|workspace>  Scope to inspect. Defaults to parser.
USAGE
}

display_path() {
  local path="$1"

  printf '%s\n' "${path#"${workspace_root}/"}"
}

iter_rstest_paths() {
  local scope="$1"
  local root

  if [[ "${scope}" == "parser" ]]; then
    root="${crates_root}/typhon-parser/tests"
  else
    root="${crates_root}"
  fi

  find "${root}" -type f -name '*.rs' | sort
}

report_rstest_names() {
  local scope="$1"
  local findings=0

  printf '%s\n' 'rstest naming advisory report'
  printf '%s\n' 'Status: advisory-only; this report never fails CI.'
  printf 'Scope: %s\n' "${scope}"

  while IFS= read -r path; do
    local line_number=0
    local report_path

    report_path="$(display_path "${path}")"

    while IFS= read -r line || [[ -n "${line}" ]]; do
      line_number=$((line_number + 1))

      if [[ "${line}" =~ ${rstest_case_regex} ]]; then
        local case_name="${BASH_REMATCH[2]:-}"
        local reason=""
        local case_label="${case_name}"

        if [[ -z "${case_name}" ]]; then
          case_label="anonymous"
          reason='anonymous #[case] attribute; use #[case::descriptive_name(...)]'
        elif [[ "${case_name}" =~ ${poor_rstest_name_regex} ]]; then
          reason='case name is too generic; describe the syntax behavior or boundary'
        fi

        if [[ -n "${reason}" ]]; then
          findings=$((findings + 1))

          printf -- '- %s:%s [%s] %s\n' \
            "${report_path}" \
            "${line_number}" \
            "${case_label}" \
            "${reason}"
        fi
      fi
    done < "${path}"
  done < <(iter_rstest_paths "${scope}")

  if [[ "${findings}" -eq 0 ]]; then
    printf '%s\n' 'No anonymous or poorly named rstest cases were found.'
  else
    printf 'rstest naming findings: %s\n' "${findings}"
  fi
}

report_snapshot_churn() {
  local snapshots=()

  while IFS= read -r path; do
    snapshots+=("${path}")
  done < <(
    find "${workspace_root}" \
      \( -path "${workspace_root}/.git" \
      -o -path "${workspace_root}/.venv" \
      -o -path "${workspace_root}/target" \) -prune \
      -o -type f \( -name '*.snap' -o -name '*.snap.new' \) -print | sort
  )

  printf '%s\n' 'Snapshot churn advisory report'
  printf '%s\n' 'Status: advisory-only; this report never fails CI.'

  if [[ "${#snapshots[@]}" -eq 0 ]]; then
    printf '%s\n' 'Deferred: no practical tracked snapshot workflow was found to inspect.'
    printf '%s\n' 'Future trigger: add a real churn check once tracked .snap files, update metadata, and'
    printf '%s\n' 'review-note conventions exist for at least one compiler layer.'
    printf '%s\n' 'Expected future checks: broad churn by layer, missing review notes, mixed semantic and'
    printf '%s\n' 'redaction-only updates, and unredacted nondeterministic values.'
    return
  fi

  printf 'Snapshot files discovered: %s\n' "${#snapshots[@]}"
  printf '%s\n' 'Review these files for layer grouping, review notes, and redaction boundaries:'

  local snapshot
  for snapshot in "${snapshots[@]}"; do
    printf -- '- %s\n' "$(display_path "${snapshot}")"
  done
}

run_all() {
  report_rstest_names parser
  printf '\n'
  report_snapshot_churn
}

main() {
  local report="${1:-}"
  shift || true

  case "${report}" in
    all)
      run_all
      ;;
    rstest-names)
      local scope="parser"

      while [[ "$#" -gt 0 ]]; do
        case "$1" in
          --scope)
            if [[ "$#" -lt 2 ]]; then
              printf '%s\n' 'error: --scope requires parser or workspace' >&2
              return 2
            fi

            scope="$2"
            shift 2
            ;;
          *)
            printf 'error: unknown option: %s\n' "$1" >&2
            usage >&2
            return 2
            ;;
        esac
      done

      if [[ "${scope}" != "parser" && "${scope}" != "workspace" ]]; then
        printf 'error: invalid scope: %s\n' "${scope}" >&2
        return 2
      fi

      report_rstest_names "${scope}"
      ;;
    snapshot-churn)
      report_snapshot_churn
      ;;
    -h | --help | help | '')
      usage
      ;;
    *)
      printf 'error: unknown report: %s\n' "${report}" >&2
      usage >&2
      return 2
      ;;
  esac
}

main "$@"
