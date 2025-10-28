use colored::Colorize;

pub fn combination_header() {
    let separator = "=".repeat(50);
    println!("\n{}", separator.blue().bold());
    println!("MODE: COMBINATION (C(n, k)) = n! / (k!(n-k)!)");
    println!("{}", separator.blue().bold());
}

pub fn get_combination_input() -> inquire::error::InquireResult<(u64, u64)> {
    loop {
        let n = inquire::CustomType::<u64>::new(
            "[?] Enter value for n (Total items, must be non-negative):", // Translated
        )
        .with_error_message("Input must be a non-negative integer.") // Translated
        .prompt()?;

        let k = inquire::CustomType::<u64>::new("[?] Enter value for k (Items chosen, k <= n):") // Translated
            .with_error_message("Input must be a non-negative integer.") // Translated
            .prompt()?;

        if n < k {
            let err_msg = format!(
                "{} The value of k ({}) cannot be greater than the value of n ({}). Please try inputting again.", // Translated
                "[✖ ERROR!]".red().bold(),
                k,
                n
            );
            println!("{}", err_msg);

            let _ = inquire::Text::new("Tekan ENTER untuk memasukkan ulang nilai n dan k...")
                .with_default("")
                .prompt();
            continue;
        }

        return Ok((n, k));
    }
}

pub fn print_combination_result(n: u64, k: u64) -> inquire::error::InquireResult<u8> {
    let result = calculate_combination(n, k);

    let separator = "=".repeat(50);
    println!("\nCALCULATION RESULT: COMBINATION C({}, {})", n, k);
    println!("{}", separator.blue());

    println!("Calculation Details:");
    println!(" • n (Total items)    : {}", n);
    println!(" • k (Chosen)       : {}", k);
    println!(
        " • Formula             : C(n, k) = {}! / ({}! * ({} - {})!)",
        n, k, n, k
    );

    let separator_short = "-".repeat(50);
    println!("{}", separator_short);

    println!(
        "FINAL RESULT C({}, {}) = {}",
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

fn calculate_combination(n: u64, k: u64) -> u128 {
    if n < k {
        return 0;
    }
    if n == 0 || k == n {
        return 1;
    }

    let k = std::cmp::min(k, n - k);

    let mut numerator: u128 = 1;
    for i in (n - k + 1)..=n {
        numerator *= i as u128;
    }

    let denominator = (1..=k as u128).product::<u128>();
    numerator / denominator
}
