#!/bin/sh
# A long address as an OSC 8 link in the left pane of a tmux window split in two, for
# `tests/links_tmux.rs`: tmux draws the pane's rows itself, one link over rows that do not wrap.
# `$1` is the right pane's width, chosen so that the left is 31 columns: the fourth row of the
# link then begins `https://sdk.example.org/`. With `show` it is the pane's own program.
a='https://accounts.example.com/o/oauth2/auth?response_type=code&client_id=1234567&redirect_uri='
b='https://sdk.example.org/authcode.html&scope=openid+email&state=abcdef&access_type=offline'
if [ "$1" = show ]; then
  printf 'Go to the following link in your browser:\n\n'
  printf '\033]8;;%s\033\\%s\033]8;;\033\\\n\n' "$a$b" "$a$b"
  printf 'Enter authorization code: '
  exec sleep 20
fi
exec tmux -L oneterm-link -f /dev/null start-server \; \
  set -as terminal-features ',*:hyperlinks' \; set -g status off \; \
  new-session "sh '$0' show" \; split-window -h -l "$1" 'sleep 20'
