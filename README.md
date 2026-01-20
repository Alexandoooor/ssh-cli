# ssh-cli

Run commands on multiple nodes over ssh.

Some while ago I found myself running `df -h` on many machines over ssh and parsing its output.
I decided to write a program to automate this while trying out Rust simultaneously.

### Features

- Run commands on multiple nodes over ssh
- Pretty-print and highlight output (e.g color code disk usage criticality.)
- Log output to file for future reference
- Pretty-print logs from file
