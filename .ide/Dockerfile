# .ide/Dockerfile

FROM cnbcool/default-dev-env:latest

RUN code-server --install-extension rust-lang.rust-analyzer \
    && code-server --install-extension tamasfe.even-better-toml \
    && code-server --install-extension usernamehw.errorlens \
    && code-server --install-extension chanhx.crabviz

# clan-code-extension
RUN code-server --uninstall-extension cloudstudio.live-server && \
    code-server --uninstall-extension tencent-cloud.coding-copilot && \
    code-server --uninstall-extension cnbcool.cnb-welcome

RUN wget https://cnb.cool/rzhangsan/cloud-native-build/-/releases/download/0.0.0/debian12_etc_apt_sources.list.txt && \
    cp debian12_etc_apt_sources.list.txt /etc/apt/sources.list && \
    rm -rf debian12_etc_apt_sources.list.txt

RUN apt update && apt-get update && \
    apt-get install -y \
        git wget flex bison gperf tree curl file \
        python3 python3-pip python3-venv \
        cmake ninja-build ccache \
        libffi-dev libssl-dev \
        dfu-util libusb-1.0-0 \
        gcc build-essential pkg-config \
        libcap2-bin nginx nginx-full nginx-extras rclone \
        locales && \
    rm -rf /var/lib/apt/lists/*

ENV RUSTUP_DIST_SERVER="https://rsproxy.cn"
ENV RUSTUP_UPDATE_ROOT="https://rsproxy.cn/rustup"

# 安装 rustup
RUN curl --proto '=https' --tlsv1.2 -sSf https://rsproxy.cn/rustup-init.sh | sh -s -- -y && \
    . /root/.cargo/env

ENV PATH="/root/.cargo/bin:$PATH"

# rust cargo 换源
RUN wget https://cnb.cool/rzhangsan/cloud-native-build/-/releases/download/0.0.0/source.crates-io && \
    cp source.crates-io /root/.cargo/config && \
    rm -rf source.crates-io
