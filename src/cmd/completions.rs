//! Shell completion that hands everything to git's own, with glance's short names
//! spelled out first, so `g sw <tab>` completes like `git switch <tab>`.

use crate::cli::{Shell, git_aliases};

pub fn run(shell: Shell) {
    print!("{}", script(shell));
}

fn script(shell: Shell) -> String {
    let aliases = git_aliases();
    match shell {
        // zsh's `_git` reads the command from `words`.
        Shell::Zsh => {
            let cases: String = aliases.iter().map(|(a, c)| format!("      {a}) words[2]={c} ;;\n")).collect();
            format!(
                "_glance() {{\n  if (( CURRENT > 2 )); then\n    case $words[2] in\n{cases}    esac\n  fi\n  service=git _git\n}}\ncompdef _glance glance\n"
            )
        }
        // git's bash completion calls `_git_<command>` for each command, aliases too.
        Shell::Bash => {
            let fns: String = aliases
                .iter()
                .map(|(a, c)| {
                    format!("declare -F _git_{a} >/dev/null || _git_{a}() {{ _git_{}; }}\n", c.replace('-', "_"))
                })
                .collect();
            format!("{fns}__git_complete glance __git_main\n")
        }
        // shortcut: fish completes git's commands but not glance's short names; spell them out if asked.
        Shell::Fish => "complete -c glance -w git\n".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_names_complete_as_git_commands() {
        let zsh = script(Shell::Zsh);
        assert!(zsh.contains("sw) words[2]=switch ;;") && zsh.contains("st) words[2]=status ;;"), "{zsh}");
        assert!(zsh.contains("wt) words[2]=worktree ;;") && !zsh.contains("repos"), "{zsh}");
        assert!(script(Shell::Bash).contains("_git_cp() { _git_cherry_pick; }"));
    }
}
