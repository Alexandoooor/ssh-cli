# ssh-cli

Run commands on multiple nodes over ssh.

Some while ago I found myself running `df -h` on many machines over ssh and parsing its output.
I decided to write a program to automate this while trying out Rust simultaneously.

### Features

- Run commands on multiple nodes over ssh
- Pretty-print and highlight output (e.g color code disk usage criticality.)
- Log output to file for future reference
- Pretty-print logs from file

#### Example config file

Config file location `~/.config/ssh-cli/config.toml`.

```toml
log_file_path = "/tmp"

[[nodes]]
user = "user"
host = "192.168.1.1"

[[nodes]]
user = "user"
host = "some_node_1.homelab.net"

[[nodes]]
user = "user"
host = "some_node_2.homelab.net"
```
