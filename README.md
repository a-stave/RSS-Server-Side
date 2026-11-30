# RSS-Server-Side

An Open Source web-based feed reader built for ease of use and efficient fetching. Part of CS Capstone FW26!

# Project Overview

Welcome to _RSS Server-side,_ an open-source web server for monitoring web resources. It provides a reusable backend service that makes it easy for client-side applications to track updates without having to implement their own polling, caching, and conditional request logic. Our goal is to make a server that embodies "politeness," using `ETag` and `Last-Modified` to minimize unnecessary requests while making it easier for developers to build apps that use popular protocols like RSS and Atom.

> **Note:** This project is being developed as part of PSU's CS Capstone, Fall-Winter cycle. Ownership of _RSS Server-side_ will revert to our sponsor at the conclusion of this cycle in March 2027!

<br />

## Features

### TODO

- Monitor URLs for changes, hashing pages where `ETag` or `Last-Modified` are unavailable.
- Support HTTP caching and conditional requests.
- Provide a browser-accessible API using Cross-Origin Resource Sharing (CORS).
- Support self-hosted and "hub" deployments.

<br />

## Installation

### Prerequisites

[Install Rust](https://rustup.rs/) if you haven't already.

### Clone the repo

```
git clone https://github.com/a-stave/RSS-Server-Side.git
cd RSS-Server-Side
```

[TODO: If we turn this into a crate or docker image add those here; `curl`, `wget`, and `brew` are also popular, but haven't looked into what that entails. See []]

### Building & Running (WIP)

```
// Build the project
cargo build

// Run the project
cargo run

// Run a release build
cargo run --release
```

#### Creating a dev database (WIP)

This tool is intended for use with PostgreSQL. Scripts for setting up a development database are included in the `devdb.sh` file and should be used to ensure your local version is compatible with the rest of the team's.

```
// Initialize a local database
./devdb.sh init

// Start an existing development database
./devdb.sh start

// Connect to a running development database
./devdb.sh connect

// Check the status of a development database
./devdb.sh status

// Stop a running development database
./devdb.sh stop

// Force deletion of an existing development database (5 second wait)
./devdb.sh delete
```

<br />

### Build Configuration (WIP)

[TODO: Let user specify port, CORS, other stuff as well?]

| Environment<br />Variable | Description |
| :-----------------------: | ----------- |
|          `TODO`           | lorem ipsum |

## Contributing

In order to minimize issues, the team should adhere to the following:

1. Always start a task from the most up-to-date `main` branch.
2. Always develop in a feature branch. (Naming conventions below.)
3. Where desirable, make sure you write unit tests within your source module. If your code breaks an existing integration test, you may patch the test yourself, or disable it and create an issue or communicate over the team Discord.
4. Pull requests require at least **two** approving reviews and green tests before merging to `main`.

<br />

| Type          | Example              |
| ------------- | -------------------- |
| Feature       | `feat/caching`       |
| Bug fix       | `fix/name-collision` |
| Tests         | `test/log-to-CLI`    |
| Documentation | `doc/readme`         |

## License

Copyright (C) 2026 The RSS-Server-Side Contributors

This project is licensed under the GNU Affero General Public License, version 3 only
(AGPL-3.0-only). See [LICENSE](LICENSE) for the full text.

Because this is a network service, the AGPL requires that users interacting with a
modified version over a network be offered the corresponding source code.
