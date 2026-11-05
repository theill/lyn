ZDOTDIR=$LYN_USER_ZDOTDIR
[[ -r $ZDOTDIR/.zlogin ]] && source "$ZDOTDIR/.zlogin"
unset LYN_USER_ZDOTDIR LYN_SHELL_DIR
# Hooks use builtins only: no subprocess per prompt or command.
autoload -Uz add-zsh-hook
_lyn_preexec() { builtin printf '\e]777;command;%s\a' "${(V)1}"; }
_lyn_precmd() {
  local result=$?
  builtin printf '\e]777;done;%s\a\e]777;cwd;%s\a' "$result" "${(V)PWD}"
}
add-zsh-hook preexec _lyn_preexec
add-zsh-hook precmd _lyn_precmd
# Respect existing custom prompts; replace only zsh's factory prompt.
if [[ $PROMPT == '%m%# ' || $PROMPT == '%n@%m %1~ %# ' ]]; then
  PROMPT=$'%F{blue}%~%f %(?.%F{green}.%F{red})❯%f '
fi
