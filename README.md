
# Fibonacci Number Generator

A simple Rust program that calculates the nth Fibonacci number with user input and basic error handling.

## Fibonacci Sequence

- F(0) = 0
- F(1) = 1
- F(n) = F(n-1) + F(n-2)

## How It Works

1. Prompts the user for a whole number (n)
2. Calculates the nth Fibonacci number iteratively
3. Displays the result

## Usage

```bash
cargo run
```

```
Please type in your number
> 10
Your Fib number is 55
```

#### Limitations

- Uses u128 (max ~3.4e38), which limits input to ~186 (Fibonacci numbers grow exponentially)
- Larger inputs may panic due to overflow


#### License

MIT
