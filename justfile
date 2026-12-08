set default-list

set unstable
set lists

mod database 'justfiles/database.just'

# TODO: a windows equivalent
[unix]
export RUST_ICU_MAJOR_VERSION_NUMBER := `pkg-config --modversion icu-uc | cut -d. -f1`

[windows]
set shell := ["powershell.exe", "-NoLogo", "-Command"]
[windows]
set script-interpreter := ["powershell.exe", "-NoLogo", "-Command"]

export SECRET_DIR := absolute_path("secrets")

alias ms := make-secrets
make-secrets:
    cargo run -p scripts --bin make_secrets

alias c := cargo
cargo +COMMAND='help':
    cargo {{ COMMAND }}

alias b := build
[arg('RELEASE', long='release', short='r', value='--release')]
[arg('VERBOSE', long='verbose', short='v', value='--verbose')]
build RELEASE='' VERBOSE='':
    cargo build --workspace {{ RELEASE }} {{ VERBOSE }}

alias s := start
[arg('LIST', long='list', short='l', value='')]
[arg('RELEASE', long='release', short='r', value='--release')]
start BINARY='backend' RELEASE='' LIST='':
    cargo run {{ RELEASE }} --bin {{ if LIST == '' { BINARY } }}

alias l := lint
[env('RUSTFLAGS', '-Dwarnings')]
lint:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets --all-features

alias t := test
test:
    cargo test --workspace

[arg('OVERWRITE', long='no-preserve-auth-schema', value='--force')]
[confirm("This operation will probably mess up some important data\ncontinue? [Y/n]")]
auth-schema OVERWRITE='':
    better-auth-rs generate \
        --database postgres --generate-id uuid \
        --plugins jwt,username,anonymous,admin \
        --rate-limit-database \
        --schema-config misc/better-auth-schema-config.json \
        --output misc/auth_schema.rs {{ OVERWRITE }}

alias db := database
alias dbu := database::url
alias dbm := database::migrate
alias dbr := database::refresh
alias dbf := database::fresh
