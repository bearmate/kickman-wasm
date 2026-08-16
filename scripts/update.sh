#!/usr/bin/env bash
set -euo pipefail

systemctl stop kickman

install -m 755 kickman-server /opt/kickman/kickman-server

rm -rf /opt/kickman/frontend
cp -r frontend /opt/kickman/frontend

systemctl start kickman
