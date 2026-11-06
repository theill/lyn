#!/bin/bash
# Checks which words Lyn's zsh integration colors as commands.
set -euo pipefail
cd "$(dirname "$0")/.."
fn=$(sed -n '/^  _lyn_highlight() {/,/^  }/p' assets/shell/.zlogin)
zsh -f -c "$fn"'
alias ll="ls -l"
mytool() { :; }
typeset -ga region_highlight
failed=0
check() {
  local BUFFER=$1 r got="" s e
  region_highlight=("0 1 standout")
  _lyn_highlight
  [[ ${region_highlight[1]} == "0 1 standout" ]] || { print -r -- "dropped a foreign highlight for: $1"; failed=1; }
  for r in ${(M)region_highlight:#*memo=lyn*}; do
    s=${r%% *}; e=${${r#* }%% *}; got+="${BUFFER[s+1,e]},"
  done
  [[ $got == $2 ]] || { print -r -- "FAIL ${(qq)1}: got ${(qq)got}, want ${(qq)2}"; failed=1; }
}
check "pwd" "pwd,"
check "PWD" "PWD,"
check "pw" ""
check "ls -la | grep pwd" "ls,grep,"
check "cd /tmp && ll" "cd,ll,"
check "FOO=1 make test" "make,"
check "sudo -u root ls -la" "sudo,ls,"
check "nosuch arg && git status" "git,"
check "mytool; echo hi" "mytool,echo,"
check $'"'"'ls\npwd'"'"' "ls,pwd,"
check "echo \"ls | pwd\" | wc -l" "echo,wc,"
check "/bin/ls /tmp" "/bin/ls,"
check "   pwd   " "pwd,"
LYN_COMMAND_STYLE=none check "pwd" ""
(( failed )) && exit 1
print "shell highlight: ok"'
