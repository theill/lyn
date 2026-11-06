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
# Color recognized commands while typing, like Warp. A word counts as a command when
# zsh can run it: PATH programs, builtins, aliases, functions and keywords. Builtins
# only, so it stays cheap on every keystroke. Set LYN_COMMAND_STYLE to a zsh highlight
# spec (for example fg=cyan,bold) to restyle it, or to none to turn it off. A
# highlighter you already load, such as zsh-syntax-highlighting, takes precedence.
# Needs zsh 5.9 for memo=, which lets us find our ranges after zsh shifts them on edits.
autoload -Uz is-at-least
if [[ -o zle && -z ${ZSH_HIGHLIGHT_VERSION:-}${FAST_HIGHLIGHT_VERSION:-} ]] &&
   is-at-least 5.9 && autoload -Uz add-zle-hook-widget 2>/dev/null; then
  _lyn_highlight() {
    emulate -L zsh
    setopt extended_glob
    # Replace only our own entries; other widgets may highlight too.
    region_highlight=(${region_highlight:#*memo=lyn*})
    local style=${LYN_COMMAND_STYLE:-fg=green,bold}
    [[ $style == none || -z $BUFFER || $#BUFFER -gt 4096 ]] && return
    local word plain before tail=$BUFFER
    local -a found
    local -i offset=0 start expect=1 wrapped=0
    for word in ${(z)BUFFER}; do
      before=${tail%%"$word"*}
      if [[ $before == $tail ]]; then
        # The lexer reports a newline as ";".
        [[ $word == ';' ]] || break
        before=${tail%%$'\n'*}
        [[ $before == $tail ]] && break
        tail=${tail[$#before+2,-1]}
        (( offset += $#before + 1 ))
        expect=1 wrapped=0
        continue
      fi
      tail=${tail[$#before+$#word+1,-1]}
      (( start = offset + $#before, offset = start + $#word ))
      case $word in
        ('|'|'||'|'&&'|';'|'&'|'|&'|'&!'|'&|'|';;'|';&'|';|'|'('|'{'|'!'|'$('|'`')
          expect=1 wrapped=0
          continue ;;
      esac
      (( expect )) || continue
      # Leading assignments and a wrapper's options come before the command.
      [[ $word == [[:IDENT:]]##=* ]] && continue
      (( wrapped )) && [[ $word == -* ]] && continue
      plain=${(Q)word}
      if ! whence -- "$plain" >/dev/null 2>&1; then
        # After sudo and friends, keep looking past option values like "-u root".
        (( wrapped )) || expect=0
        continue
      fi
      found+=("$start $offset $style,memo=lyn")
      case $plain in
        (sudo|doas|nohup|nice|time|env|command|builtin|exec|noglob|nocorrect|caffeinate|xargs|watch)
          wrapped=1 ;;
        (if|then|else|elif|do|while|until|coproc)
          wrapped=0 ;;
        (*)
          expect=0 wrapped=0 ;;
      esac
    done
    region_highlight+=($found)
  }
  add-zle-hook-widget line-pre-redraw _lyn_highlight
fi
