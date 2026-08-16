#!/usr/bin/env bash
set -euo pipefail

if ! id kickman >/dev/null 2>&1; then
    useradd \
        --system \
        --home /var/lib/kickman \
        --shell /usr/sbin/nologin \
        kickman
fi

install -d -o root -g root /opt/kickman
install -d -o kickman -g kickman /var/lib/kickman
install -d -o root -g kickman -m 750 /etc/kickman

install -m 755 kickman-server /opt/kickman/kickman-server

rm -rf /opt/kickman/frontend
cp -r frontend /opt/kickman/frontend

if [ ! -f /etc/kickman/kickman.env ]; then
    secret="$(head -c 64 /dev/urandom | base64 | tr -d '\n')"

    cat > /etc/kickman/kickman.env <<EOF
ROCKET_SECRET_KEY=${secret}
EOF

    chmod 640 /etc/kickman/kickman.env
    chown root:kickman /etc/kickman/kickman.env
fi

if [ ! -f /etc/kickman/kickman.toml ]; then
    install \
        -o root \
        -g kickman \
        -m 0640 \
        kickman.toml \
        /etc/kickman/kickman.toml
fi

install -m 644 kickman.service /etc/systemd/system/kickman.service

systemctl daemon-reload
systemctl enable --now kickman
