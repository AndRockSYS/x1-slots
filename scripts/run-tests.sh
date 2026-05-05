#!/bin/bash

# Ensure these match the ports in er-start.sh
export EPHEMERAL_PROVIDER_ENDPOINT="http://127.0.0.1:7799"
export EPHEMERAL_WS_ENDPOINT="ws://127.0.0.1:7800"

# Anchor needs to know it's talking to a local cluster
# even though the provider URL is overridden by the vars above
anchor test \
  --provider.cluster localnet \
  --skip-local-validator \
  --skip-build \
  --skip-deploy