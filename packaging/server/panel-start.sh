#!/bin/sh
# Starts sunset-server in the server folder of a hosting panel (the Pterodactyl egg; docs/hosting.md).
# The program sits in ./sunset/, the prepared game files in ./resources/. The first start writes server.toml
# from the panel's SUNSET_* variables (sunset-server init: SUNSET_EULA, WORLD, SEED, WHITELIST, PLAYERS, OP,
# ONLINE); the port always follows the panel's allocation (SERVER_PORT).
cd "$(dirname "$0")" || exit 1
if [ ! -f server.toml ]; then
  ./sunset/sunset-server init --yes --port "${SERVER_PORT:-25565}" || exit 1
fi
sed -i "s/^port = .*/port = ${SERVER_PORT:-25565}/" server.toml
exec ./sunset/sunset-server run
