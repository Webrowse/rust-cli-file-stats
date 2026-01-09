# rust-cli-file-stats

## What this does
A small CLI tool that reads a file of numbers and prints min, max, and average.

## Initial problems
- Panicked on empty files
- Panicked on invalid input
- Poor ownership choices
- Unclear error boundaries

## Changes made
- Removed panics from user input paths
- Handled empty input explicitly
- Used borrowing for read-only data
- Reported errors at the CLI boundary

## Error handling policy
- Invalid lines are skipped
- Empty input is treated as an error
- File I/O errors are reported and exit the program

## What I learned
- Where error handling belongs in a CLI
- How ownership affects API design (Ref in owned out)
- Why silent failure is worse than crashing
