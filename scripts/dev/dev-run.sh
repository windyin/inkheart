#!/usr/bin/env bash
basicauth=false
firebase=false
credentials="user:password"

while [[ $# -gt 0 ]]; do
    case "$1" in
        --firebase)
            firebase=true
            shift
            ;;
        --basicauth)
            basicauth=true
            if [[ -n $2 && ! $2 == -* ]]; then
                credentials="$2"
                shift
            fi
            shift
            ;;
        *)
            echo "Unknown option: $1"
            exit 1
            ;;
    esac
done

echo $credentials

file="./lib/libpdfium.a"

if [ ! -f "$file" ]; then
    echo "Missing $file, aborting..."
    exit 1
fi

# Validate exclusive switches
if [ "$basicauth" = true ] && [ "$firebase" = true ]; then
    echo "-basicauth and -firebase are exclusive switches. Please provide only one of them."
    exit 1
fi

dockerComposeCommand="docker compose -f dev/docker-compose.dev.yml"

if [ "$basicauth" = true ]; then
    IFS=":" read -r username password <<< "$credentials"
    
    # for some reason I can't touch .htpasswd directly, might be my computer.
    touch ./dev/nginx/htpasswd
    mv ./dev/nginx/htpasswd ./dev/nginx/.htpasswd
    printf "$username:$(openssl passwd -apr1 $password)\n" >> ./dev/nginx/.htpasswd

    # use basic auth env
    dockerComposeCommand+=" --env-file dev/.env.basicauth"
fi

if [ "$firebase" = true ]; then
    # use firebase env
    dockerComposeCommand+=" --env-file dev/.env.firebase"
fi

dockerComposeCommand+=" watch"

eval "$dockerComposeCommand"