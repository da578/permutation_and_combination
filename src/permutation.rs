use colored::Colorize;

pub fn permutation_header() {
    let separator = "=".repeat(50);
    println!("{}", separator.blue().bold());
    println!("MODE: PERMUTATION (P(n, k) = n! / (n-k)!)");
    println!("{}", separator.blue().bold());
}

pub fn get_permutation_input() -> inquire::error::InquireResult<(u64, u64)> {
    loop {
        let n = inquire::CustomType::<u64>::new(
            "[?] Enter value for n (Total items, must be non-negative):",
        )
        .with_error_message("Input must be a non-negative integer.")
        .prompt()?;

        let k = inquire::CustomType::<u64>::new("[?] Enter value for k (Items chosen, k <= n):")
            .with_error_message("Input must be a non-negative integer.")
            .prompt()?;

        if k > n {
            let err_msg = format!(
                "{} The value of k ({}) cannot be greater than the value of n ({}). Please try inputting again.", // Translated
                "[✖ ERROR!]".red().bold(),
                k,
                n
            );
            println!("{}", err_msg);

            let _ = inquire::Text::new("Press ENTER to re-enter values for n and k...") // Translated
                .with_default("")
                .prompt();
            continue;
        }

        return Ok((n, k));
    }
}

pub fn print_permutation_result(n: u64, k: u64) -> inquire::error::InquireResult<u8> {
    let result = calculate_permutation(n, k);

    let separator = "=".repeat(50);
    println!("\nCALCULATION RESULT: PERMUTATION P({}, {})", n, k);
    println!("{}", separator.blue());

    println!("Calculation Details:");
    println!(" • n (Total items)    : {}", n);
    println!(" • k (Chosen)       : {}", k);
    println!(
        " • Formula             : P(n, k) = {}! / ({} - {})!",
        n, n, k
    );

    let separator_short = "-".repeat(50);
    println!("{}", separator_short);

    println!(
        "FINAL RESULT P({}, {}) = {}",
        n,
        k,
        result.to_string().yellow().bold()
    );
    println!("{}", separator_short);

    let options = vec![
        "Calculate again with the same mode",
        "Return to Main Menu",
        "Exit Program",
    ];

    let choice = inquire::Select::new("[?] Next Options:", options).prompt()?;
    match choice {
        "Calculate again with the same mode" => Ok(1),
        "Return to Main Menu" => Ok(2),
        "Exit Program" => Ok(3),
        _ => unreachable!(),
    }
}

fn calculate_permutation(n: u64, k: u64) -> u128 {
    if n < k {
        return 0;
    }

    let mut result: u128 = 1;
    for i in (n - k + 1)..=n {
        result *= i as u128
    }

    result
}
