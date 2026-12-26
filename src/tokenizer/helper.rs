pub(super) fn is_valid_var_start(char: char) -> bool {
    char.is_ascii_alphabetic() || char == '_'
}

pub(super) fn is_valid_var_char(char: char) -> bool {
    char.is_ascii_alphanumeric() || char == '_'
}

pub(super) fn add_meta_info(source: String, current_line: usize, current_column: usize) -> String {
    let split = source.split("\n");
    let mut i: usize = 1;
    split
        .map(|line| {
            let mut formatted = format!("{i:0>4} | {line}\n");
            i += 1;
            if current_line + 1 == i {
                let line_err_msg = "err here";
                formatted.push_str(
                    format!("{} {}^\n", line_err_msg, "-".repeat(current_column - 3)).as_ref(),
                );
            }
            formatted
        })
        .collect()
}
