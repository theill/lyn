# Lyn's shell integration for bash. Add this line to ~/.bashrc:
#   [[ $TERM_PROGRAM == Lyn ]] && source "$HOME/Library/Application Support/Lyn/shell/lyn.bash"
# It sends the standard OSC 133 marks (a command starting, with its command line, and
# finishing, with its exit status) and OSC 7 for the folder, so Lyn's command journal,
# pane names and long-command notifications work in bash too. Works with bash 3.2.
[[ -n ${__lyn_bash:-} ]] && return
__lyn_bash=1
__lyn_urlencode() {
  local text=$1 out= c i
  for ((i = 0; i < ${#text}; i++)); do
    c=${text:i:1}
    case $c in
      [a-zA-Z0-9/._~-]) out+=$c ;;
      *) printf -v c '%%%02X' "'$c"; out+=$c ;;
    esac
  done
  printf '%s' "$out"
}
__lyn_at_prompt=
__lyn_in_command=
__lyn_code() { __lyn_status=$?; }
__lyn_preexec() {
  # Only the first command after a prompt, not each one in PROMPT_COMMAND.
  [[ -z $__lyn_at_prompt ]] && return
  __lyn_at_prompt=
  __lyn_in_command=1
  builtin printf '\e]133;C;cmdline=%s\a' "$(__lyn_urlencode "$BASH_COMMAND")"
}
__lyn_precmd() {
  [[ -n $__lyn_in_command ]] && builtin printf '\e]133;D;%s\a' "${__lyn_status:-0}"
  __lyn_in_command=
  builtin printf '\e]7;file://%s%s\a' "$HOSTNAME" "$(__lyn_urlencode "$PWD")"
  __lyn_at_prompt=1
}
trap '__lyn_preexec' DEBUG
PROMPT_COMMAND="__lyn_code${PROMPT_COMMAND:+; $PROMPT_COMMAND}; __lyn_precmd"
