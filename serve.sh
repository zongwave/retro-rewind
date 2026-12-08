#!/usr/bin/env bash
# Compatibility shim: the real server lives in tools/serve.sh.
exec "$(cd "$(dirname "$0")" && pwd)/tools/serve.sh" "$@"
