# Lean QNX SDP 8.0 build container for Apple Silicon Macs.
# Same approach as QNX's docker-mac (https://gitlab.com/qnx/projects/docker-mac):
# the Linux x86_64 SDP host tools run in a linux/amd64 container, with the SDP
# installed on the Mac and bind-mounted in. Minus the ROS 2 / Python 3.11 extras.
# Platform comes from `docker build --platform linux/amd64` in create-container.sh.
FROM ubuntu:24.04

ARG DEBIAN_FRONTEND=noninteractive
RUN apt-get update && apt-get install -y --no-install-recommends \
        build-essential ca-certificates curl file git python3 xz-utils bc rsync \
        openssh-client sudo less libclang-dev clang \
    && rm -rf /var/lib/apt/lists/*

ARG USER_NAME
ARG USER_ID
ARG GROUP_ID
# ubuntu:24.04 ships a uid-1000 "ubuntu" user; remove it so any uid/gid fits.
RUN userdel -r ubuntu 2>/dev/null || true; \
    getent group ${GROUP_ID} || groupadd --gid ${GROUP_ID} ${USER_NAME}; \
    useradd --uid ${USER_ID} --gid ${GROUP_ID} --create-home --shell /bin/bash ${USER_NAME}; \
    echo "${USER_NAME} ALL=(ALL) NOPASSWD:ALL" > /etc/sudoers.d/${USER_NAME}
USER ${USER_NAME}
WORKDIR /home/${USER_NAME}

# Rust: QNX 8.0 targets are Tier 3 upstream, so nightly + rust-src (-Zbuild-std).
RUN curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain nightly-2026-11-29 \
        --component rust-src --component clippy --component rustfmt
ENV PATH=/home/${USER_NAME}/.cargo/bin:${PATH}
# bindgen generates src/sys/resmgr_aarch64.rs from the SDP headers (bindgen/generate.sh).
RUN cargo install bindgen-cli --locked --version 0.73.2

# Load the SDP environment in every interactive shell when it is mounted.
RUN echo '[ -f "$HOME/qnx800/qnxsdp-env.sh" ] && source "$HOME/qnx800/qnxsdp-env.sh" >/dev/null' >> ~/.bashrc
CMD ["/bin/bash"]
