# mythn

A small command-line utility for exploring mythological names.

## Usage

Quick install with cargo
```bash
cargo install mythn
```

```bash
# Search names containing "odin"
mythn -q odin

# Filter by pantheon
mythn -p norse

# Limit the number of results
mythn -l 10

# Combine filters
mythn -p norse -q r -l 10

# Display help
mythn --help
```

## Data source

The mythology dataset is provided by [Mythology Names Dataset](https://github.com/repushko/mythology_names_dataset).

The dataset is released under the **CC0 1.0 Universal** license, allowing free use, modification, and redistribution.

- [CC0 1.0 Universal License](https://creativecommons.org/publicdomain/zero/1.0/)
