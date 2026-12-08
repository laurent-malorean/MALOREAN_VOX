#!/usr/bin/env bash
# Détecteur de secrets (doc/security.md), à sourcer : scripts/ci.sh et scripts/tests/test-secrets.sh.
# Deux modes, choisis par secrets_scan :
#   - en local (hook de commit) : le contenu indexé, documentation comprise ;
#   - sur GitHub Actions (variable GITHUB_ACTIONS) : les commits poussés, car rien n'y est indexé. La plage vient
#     de variables d'environnement posées par le workflow : VOX_GH_EVENT (push | pull_request), VOX_GH_BEFORE et
#     VOX_GH_AFTER (push), VOX_GH_PR_BASE et VOX_GH_PR_HEAD (pull request), VOX_GH_DEFAULT_BRANCH.
# Codes de retour : 0 propre, 1 fuite détectée, 2 analyse impossible (outil absent, dépôt ou plage invalide,
# événement inconnu). Un code 2 est un échec, jamais un passage : gitleaks sort en 0 sur une plage invalide ou un
# dossier hors dépôt, d'où les contrôles de git faits avant chaque analyse.

readonly SECRETS_LEAK_CODE=2
readonly SECRETS_NULL_SHA=0000000000000000000000000000000000000000

secrets_error() { printf '✗ %s\n' "$1" >&2; }

secrets_require_tool() {
  command -v gitleaks >/dev/null || { secrets_error "gitleaks absent (brew install gitleaks) : analyse impossible"; return 2; }
}

# secrets_run <arguments de gitleaks git…> : --exit-code dédié, pour ne pas confondre fuite et erreur d'outil.
secrets_run() {
  local status=0
  gitleaks git --exit-code "$SECRETS_LEAK_CODE" --redact --verbose --no-banner --log-level warn "$@" || status=$?
  case $status in
    0) return 0 ;;
    "$SECRETS_LEAK_CODE") secrets_error "secret détecté"; return 1 ;;
    *) secrets_error "gitleaks a échoué (code $status) : analyse impossible"; return 2 ;;
  esac
}

# secrets_require_sha <nom> <valeur> : 40 caractères hexadécimaux, rien d'autre (jamais un nom de branche ni une option
# de « git log » : la valeur finit dans la commande).
secrets_require_sha() {
  case $2 in
    *[!0-9a-fA-F]* | "") ;;
    *) [ "${#2}" -eq 40 ] && return 0 ;;
  esac
  secrets_error "$1 n'est pas un SHA de 40 caractères hexadécimaux : analyse impossible"
  return 2
}

secrets_require_repo() {
  git -C "$1" rev-parse --git-dir >/dev/null 2>&1 || { secrets_error "$1 n'est pas un dépôt Git : analyse impossible"; return 2; }
}

# secrets_scan_staged <dossier> : le contenu indexé.
secrets_scan_staged() {
  secrets_require_tool || return 2
  secrets_require_repo "$1" || return 2
  printf '  contenu indexé\n'
  secrets_run --pre-commit --staged "$1"
}

# secrets_scan_range <dossier> <révision…> : les commits désignés par les arguments de « git log ».
secrets_scan_range() {
  local dir=$1 count
  shift
  secrets_require_tool || return 2
  secrets_require_repo "$dir" || return 2
  count=$(git -C "$dir" rev-list --count "$@" 2>&1) || { secrets_error "plage invalide ($*) : $count"; return 2; }
  printf '  %s commit(s) à analyser : %s\n' "$count" "$*"
  secrets_run --log-opts="$*" "$dir"
}

# secrets_remote_range <dossier> : écrit la plage du push ou de la pull request en cours, sur une ligne.
secrets_remote_range() {
  local dir=$1 before after default default_ref
  case "${VOX_GH_EVENT:-}" in
    push)
      before=${VOX_GH_BEFORE:-}
      after=${VOX_GH_AFTER:-}
      secrets_require_sha VOX_GH_BEFORE "$before" || return 2
      secrets_require_sha VOX_GH_AFTER "$after" || return 2
      if [ "$before" != "$SECRETS_NULL_SHA" ] && git -C "$dir" cat-file -e "$before^{commit}" 2>/dev/null; then
        printf '%s..%s\n' "$before" "$after"
        return 0
      fi
      # Nouvelle branche (avant nul) ou envoi forcé dont l'ancien état est inconnu : les commits que la branche par
      # défaut n'a pas ; sans branche par défaut distincte de l'état final, tout l'historique.
      default=${VOX_GH_DEFAULT_BRANCH:-}
      default_ref="refs/remotes/origin/$default"
      if [ -n "$default" ] && git -C "$dir" rev-parse --verify -q "$default_ref" >/dev/null \
        && [ "$(git -C "$dir" rev-parse "$default_ref")" != "$(git -C "$dir" rev-parse --verify -q "$after^{commit}" || true)" ]; then
        printf '%s --not %s\n' "$after" "$default_ref"
      else
        printf '%s\n' "$after"
      fi
      ;;
    pull_request)
      secrets_require_sha VOX_GH_PR_BASE "${VOX_GH_PR_BASE:-}" || return 2
      secrets_require_sha VOX_GH_PR_HEAD "${VOX_GH_PR_HEAD:-}" || return 2
      printf '%s..%s\n' "$VOX_GH_PR_BASE" "$VOX_GH_PR_HEAD"
      ;;
    *) secrets_error "événement « ${VOX_GH_EVENT:-} » non pris en charge : analyse impossible"; return 2 ;;
  esac
}

# secrets_scan [dossier] : le mode se choisit seul (GITHUB_ACTIONS).
secrets_scan() {
  local dir=${1:-.} range_text status=0
  local -a range
  if [ -z "${GITHUB_ACTIONS:-}" ]; then
    secrets_scan_staged "$dir"
    return
  fi
  secrets_require_tool || return 2
  secrets_require_repo "$dir" || return 2
  # Un dépôt superficiel ne contient pas toute la plage : l'analyse en laisserait des commits de côté.
  if [ "$(git -C "$dir" rev-parse --is-shallow-repository)" = true ]; then
    secrets_error "dépôt superficiel (checkout sans fetch-depth: 0) : analyse impossible"
    return 2
  fi
  range_text=$(secrets_remote_range "$dir") || status=$?
  [ "$status" -eq 0 ] || return 2
  read -ra range <<<"$range_text"
  secrets_scan_range "$dir" "${range[@]}"
}
