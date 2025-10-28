# Permutation & Combination Calculator (Rust CLI)

A simple, interactive command-line interface (CLI) application written in **Rust** to calculate **Permutations** $P(n, k)$ and **Combinations** $C(n, k)$.

This project uses the `inquire` crate for an easy-to-use terminal user interface (TUI) for input handling and menu navigation.

## ✨ Features

* **Permutation Calculation:** Calculate $P(n, k) = \frac{n!}{(n-k)!}$.
* **Combination Calculation:** Calculate $C(n, k) = \frac{n!}{k!(n-k)!}$.
* **Interactive Menu:** Easy selection between calculation modes and exit options.
* **Input Validation:** Ensures $n \ge k$ and accepts only non-negative integer inputs.
* **Safe Calculation:** Uses `u128` to handle large results for wider applicability.

## 🚀 Usage

### Prerequisites

You must have **Rust** and **Cargo** installed on your system.

### Running Locally

1.  **Clone the repository:**
    ```bash
    git clone [https://github.com/YourUsername/permutation_and_combination.git](https://github.com/YourUsername/permutation_and_combination.git)
    cd permutation_and_combination
    ```

2.  **Run the application:**
    ```bash
    cargo run
    ```

The application will start with the main menu, allowing you to choose between Permutation or Combination calculation.

### Example Session
```
==================================================
Permutation & Combination Calculator
[?] CHOOSE CALCULATION OPTION:
▸ Calculate Permutation (P(n, k))
Calculate Combination (C(n, k))
Exit Program
```

## ⚙️ Calculation Logic

The calculations are optimized to prevent unnecessary factorial computations and potential overflow for intermediate results, especially for combinations where $C(n, k) = C(n, n-k)$.

### Permutation (P(n, k))

$$
P(n, k) = n \times (n-1) \times \dots \times (n-k+1)
$$

This is calculated by iterating and multiplying from $(n-k+1)$ up to $n$.

### Combination (C(n, k))

$$
C(n, k) = \frac{P(n, k)}{k!} = \frac{n \times (n-1) \times \dots \times (n-k+1)}{k \times (k-1) \times \dots \times 1}
$$

The implementation utilizes the relationship $C(n, k) = \frac{\text{numerator}}{\text{denominator}}$ where the numerator is $P(n, k)$ and the denominator is $k!$, after ensuring $k$ is minimized by using $\min(k, n-k)$.

## 🛠️ Dependencies

* [`inquire`](https://crates.io/crates/inquire): For the interactive CLI menus and user input.
* [`colored`](https://crates.io/crates/colored): For colored and bold text output in the terminal.

## 📄 License

This project is licensed under the **MIT License**. See the [LICENSE](LICENSE) file for details.