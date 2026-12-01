set default-list

set working-directory := ".."

generate_url := 'postgres://${DATABASE_USER}:${DATABASE_PASS}@${DATABASE_HOST:-127.0.0.1}:${DATABASE_PORT}/${DATABASE_NAME}'

alias u := url
@url:
    printf "The URL for your current database would be :\n"
    printf "\t{{ generate_url }}\n"

alias m := migrate
migrate *COMMAND:
    cargo run --bin migration -- --database-url {{ generate_url }} {{ COMMAND }}

alias s := status
status: (migrate 'status')

alias r := refresh
[confirm("This operation will delete all the data in the database\ncontinue? [Y/n]")]
refresh: (migrate 'refresh')

alias f := fresh
[confirm("This operation will delete all the data in the database\ncontinue? [Y/n]")]
fresh: (migrate 'fresh')
