# Bootstrap user startup files without changing them.
if [[ -n ${LYN_USER_ZDOTDIR:-} ]]; then
  ZDOTDIR=$LYN_USER_ZDOTDIR
else
  unset ZDOTDIR
fi
[[ -r ${ZDOTDIR:-$HOME}/.zshenv ]] && source "${ZDOTDIR:-$HOME}/.zshenv"
export LYN_USER_ZDOTDIR=${ZDOTDIR:-$HOME}
export ZDOTDIR=$LYN_SHELL_DIR
