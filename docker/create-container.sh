#!/bin/bash
# Builds the image and (re)creates the "qnx-build" container.
# Mounts only what's needed: the SDP (~/qnx800), the QNX licence dir (~/.qnx),
# QNX Software Center for Linux (~/qnx-qsc), and this repo.
set -euo pipefail
cd "$(dirname "$0")"
REPO="$(cd .. && pwd)"
mkdir -p "$HOME/.qnx" "$HOME/qnx800" "$HOME/qnx-qsc"   # create so Docker doesn't make them root-owned

docker build --platform linux/amd64 -t qnx800-lean \
    --build-arg USER_NAME="$(id -un)" --build-arg USER_ID="$(id -u)" --build-arg GROUP_ID="$(id -g)" .

docker rm -f qnx-build >/dev/null 2>&1 || true
docker create -it --name qnx-build --platform linux/amd64 \
    -v "$HOME/qnx800:/home/$(id -un)/qnx800" \
    -v "$HOME/.qnx:/home/$(id -un)/.qnx" \
    -v "$HOME/qnx-qsc:/home/$(id -un)/qnx-qsc" \
    -v "$REPO:/home/$(id -un)/qnx-bulkhead" \
    qnx800-lean
docker start qnx-build
echo "qnx-build is running. Shell: docker exec -it qnx-build bash"
