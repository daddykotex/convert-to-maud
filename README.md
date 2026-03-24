# Convert to maud

I needed to recursively travers directory and convert all the html documents and turn them into maud code.

This is probably a job for a bash script, given the simplicity of it, but I had trouble with `cargo install html2maud` (missing libsoup or something), so I wrote this small project that does just that.

# Usage

```bash
> convert-to-maud --help
Options for the CLI

Usage: convert-to-maud --path <PATH> --output <OUTPUT>

Options:
  -p, --path <PATH>      Path to a directory with HTML files
  -o, --output <OUTPUT>  Path to a directory to write the templates in The directory must exist and be empty
  -h, --help             Print help
  -V, --version          Print version
```