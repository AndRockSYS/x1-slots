#!/bin/bash

SESSION="magicblock"

# Check for tmux
if ! command -v tmux &> /dev/null; then
    echo "tmux is not installed. Please install it first."
    exit 1
fi

# Kill existing session to start fresh
tmux kill-session -t $SESSION 2>/dev/null

# Start new session (detached)
tmux new-session -d -s $SESSION -n "validators"

# Pane 0: Base Layer Validator
tmux send-keys -t $SESSION.0 "mb-test-validator --reset" C-m

echo "Waiting for mb-test-validator to initialize..."
until curl -s -X POST -H "Content-Type: application/json" -d '{"jsonrpc":"2.0","id":1,"method":"getHealth"}' http://localhost:8899 | grep -q "ok"; do
    sleep 1
done

# Split for the second column
tmux split-window -h -t $SESSION
# Pane 1: Build, Deploy, then Start ER
tmux send-keys -t $SESSION.1 "anchor build && anchor deploy --provider.cluster localnet && ephemeral-validator --remotes localhost --listen 127.0.0.1:7799 --lifecycle ephemeral --reset" C-m

# Wait for ER to boot
sleep 3

# Split vertically for VRF Oracle
tmux split-window -v -t $SESSION.1
tmux send-keys -t $SESSION.2 "export VRF_ORACLE_SKIP_PREFLIGHT=true && export RPC_URL=http://127.0.0.1:8899 && export WEBSOCKET_URL=ws://127.0.0.1:8900 && export RUST_LOG=info && vrf-oracle" C-m

# Attach to the session
tmux attach-session -t $SESSION