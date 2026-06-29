#!/bin/bash

function ghost_preexec() {
    # Bash stores the incoming command in this environment variable
    local cmd="$BASH_COMMAND"
    
    # Prevent infinite loops by not logging internal shell variables
    if [[ "$cmd" == "PROMPT_COMMAND" ]]; then
        return
    fi

    local cwd="$PWD"
    # Get current timestamp
    local timestamp=$(date -u +"%Y-%m-%dT%H:%M:%SZ")
    
    # Escape double quotes in the command so it doesn't break our JSON
    local safe_cmd=${cmd//\"/\\\"}
    
    # Construct the JSON payload
    local json_payload="{\"command\":\"$safe_cmd\",\"cwd\":\"$cwd\",\"timestamp\":\"$timestamp\"}"
    
    # Bash Fire-and-Forget: We wrap it in a subshell (...) and background it (&)
    (echo -e "$json_payload\n" | nc -U /tmp/ghostd.sock > /dev/null 2>&1 &)
}

# Bind the function to trigger right before every terminal command executes
trap 'ghost_preexec' DEBUG