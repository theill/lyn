#!/bin/sh
printf '\033[2J\033[H\n'
printf '\033[38;2;148;188;232m  lyn\033[0m\n'
printf '  En roligere terminal.\n\n'
printf '  \033[32m✓\033[0m  Real shells. Native windows. Metal rendering.\n'
printf '  \033[32m✓\033[0m  Tabs, splits, search and a command journal.\n'
printf '  \033[32m✓\033[0m  No AI. No account. No telemetry.\n\n'
printf '  Æblegrød · blåbær · København\n'
printf '  日本語 · 界 · λ → ∑\n\n'
printf '  '
for color in 31 32 33 34 35 36 37; do printf '\033[%sm━━━━\033[0m  ' "$color"; done
printf '\n\n  ⌘T  New tab     ⌘D  Split     ⌘P  Commands\n\n'
