pub fn peephole(asm: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    for line in asm.lines() {
        if let Some(reg) = line.strip_prefix("    pop ")
            && out.last().is_some_and(|l| l == "    push rax")
        {
            out.pop();
            if reg != "rax" {
                out.push(format!("    mov {reg}, rax"));
            }
            continue;
        }
        out.push(line.to_string());
    }
    out.join("\n") + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_peephole_removes_push_pop_same_register() {
        let asm = "    mov rax, 42\n    push rax\n    pop rax\n    leave\n";
        assert_eq!(peephole(asm), "    mov rax, 42\n    leave\n");
    }

    #[test]
    fn test_peephole_replaces_push_pop_with_mov() {
        let asm = "    push rax\n    pop rdi\n";
        assert_eq!(peephole(asm), "    mov rdi, rax\n");
    }

    #[test]
    fn test_peephole_removes_nested_pairs() {
        let asm = "    push rax\n    push rax\n    pop rax\n    pop rax\n";
        assert_eq!(peephole(asm), "\n");
    }

    #[test]
    fn test_peephole_keeps_pair_across_label() {
        let asm = "    push rax\n.L_TERNARY_END_0:\n    pop rax\n";
        assert_eq!(peephole(asm), asm);
    }

    #[test]
    fn test_peephole_keeps_non_adjacent_pair() {
        let asm = "    push rax\n    mov rax, 2\n    pop rdi\n";
        assert_eq!(peephole(asm), asm);
    }
}
