# Security

## Reporting a problem

Please don't open a public issue. Use "Report a vulnerability" in the repository's Security tab, which only the maintainers can read. Say which version, what happens and how to repeat it.

## Supported versions

ruvi is before 1.0: fixes go into the latest version only.

## What to know when you build on it

- `.rui` files and the Rust in them are compiled into the app. Treat them as code; don't compile files you don't trust.
- `<img :src>` reads and decodes the path it is given. Pictures of more than 268 million pixels are not shown, so a small file can't take all memory.
- `ruvi dev` talks to the app over a socket in a folder that only your user can open. Release builds don't have that link.
- `ruvi-net` checks TLS certificates against a built-in list of authorities, not the system's.
