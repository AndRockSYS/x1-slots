#!/bin/bash

echo "🛑 Shutting down MagicBlock environment..."

# Kill the tmux session
tmux kill-session -t magicblock 2>/dev/null

# Clean up processes
pkill -f mb-test-validator
pkill -f ephemeral-validator
pkill -f vrf-oracle

# Clean up local ledger data
if [ -d "test-ledger" ]; then
    echo "Cleaning up test-ledger..."
    rm -rf test-ledger
fi

# Clean up ephemeral storage (default directory if not specified)
# Adjust this path if you used the --storage flag
if [ -d "ledger" ]; then
    echo "Cleaning up ephemeral ledger..."
    rm -rf ledger
fi

echo "✅ Done."