# .ide/Dockerfile

FROM cnbcool/default-dev-env:latest

RUN sed -i "s@http://deb.debian.org/debian@http://mirrors.cloud.tencent.com/debian@g" /etc/apt/sources.list.d/debian.sources \
    && apt update && apt-get update \
    && apt-get install -y \
        git wget curl flex bison gperf tree libudev-dev file \
        python3 python3-pip python3-venv \
        ninja-build ccache \
        libffi-dev libssl-dev \
        dfu-util libusb-1.0-0 \
        gcc build-essential pkg-config cmake clang libclang-dev \
        qemu-system qemu-user \
        libcap2-bin nginx nginx-full nginx-extras rclone \
        locales \
    && apt-get install rabbitmq-server -y --fix-missing \
    && rm -rf /var/lib/apt/lists/*

COPY .ide/nginx.conf /etc/nginx/

ENV RUSTUP_DIST_SERVER="https://rsproxy.cn" \
    RUSTUP_UPDATE_ROOT="https://rsproxy.cn/rustup"

# 安装 rustup
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y && \
    . $HOME/.cargo/env

ENV PATH="/root/.cargo/bin:$PATH"

# rust cargo 换源
RUN wget https://cnb.cool/rzhangsan/cloud-native-build/-/releases/download/0.0.0/source.crates-io && \
    cp source.crates-io /root/.cargo/config && \
    rm -rf source.crates-io

RUN rustup show

# 下载、解压、安装 wstunnel、设置 wstunnel 的功能位、清理下载文件 
RUN curl -fLo wstunnel.tar.gz https://github.com/erebe/wstunnel/releases/download/v10.4.4/wstunnel_10.4.4_linux_amd64.tar.gz \
    && tar -xzf wstunnel.tar.gz wstunnel && chmod +x wstunnel \
    && mv wstunnel /usr/local/bin \
    && setcap cap_net_bind_service=+ep /usr/local/bin/wstunnel \
    && rm wstunnel.tar.gz

RUN code-server --install-extension rust-lang.rust-analyzer \
    && code-server --install-extension tamasfe.even-better-toml \
    && code-server --install-extension usernamehw.errorlens \
    && code-server --install-extension chanhx.crabviz \
    && code-server --install-extension Alibaba-Cloud.tongyi-lingma