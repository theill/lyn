ZDOTDIR=$LYN_USER_ZDOTDIR
[[ -r $ZDOTDIR/.zprofile ]] && source "$ZDOTDIR/.zprofile"
export LYN_USER_ZDOTDIR=$ZDOTDIR
export ZDOTDIR=$LYN_SHELL_DIR
