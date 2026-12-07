_fss() { COMPREPLY=( $(compgen -W '--depth --threads --follow-symlinks --one-file-system --count-links --apparent-size --allocated-size --exclude --format --reverse --help --version' -- "${COMP_WORDS[COMP_CWORD]}") ); }
complete -F _fss fss
