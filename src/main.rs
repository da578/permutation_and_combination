use colored::Colorize;

mod combination;
mod permutation;

fn main() -> inquire::error::InquireResult<()> {
    loop {
        let separator = "=".repeat(50);
        let letter = "Permutation & Combination Calculator";
        println!("{}", separator.blue().bold());
        println!("{}", letter.yellow().bold());
        println!("{}", separator.blue().bold());

        let options = vec![
            "Calculate Permutation (P(n, k))",
            "Calculate Combination (C(n, k))",
            "Exit Program",
        ];

        let ans = inquire::Select::new("CHOOSE CALCULATION OPTION:", options)
            .with_starting_cursor(0)
            .with_page_size(3)
            .with_help_message("Type your choice number or use the up/down arrow keys:") // Translated Help Message
            .prompt();

        let choice = match ans {
            Ok(c) => c,
            Err(_) => return Ok(()),
        };

        match choice {
            "Calculate Permutation (P(n, k))" => match handle_permutation() {
                Ok(3) => break,
                Ok(_) => continue,
                Err(_) => break,
            },
            "Calculate Combination (C(n, k))" => match handle_combination() {
                Ok(3) => break,
                Ok(_) => continue,
                Err(_) => break,
            },
            "Exit Program" => break,
            _ => continue,
        }
    }

    Ok(())
}

fn handle_permutation() -> inquire::error::InquireResult<u8> {
    permutation::permutation_header();
    match permutation::get_permutation_input() {
        Ok((n, k)) => permutation::print_permutation_result(n, k),
        Err(_) => unreachable!(),
    }
}

fn handle_combination() -> inquire::error::InquireResult<u8> {
    combination::combination_header();
    match combination::get_combination_input() {
        Ok((n, k)) => combination::print_combination_result(n, k),
        Err(_) => unreachable!(),
    }
}
