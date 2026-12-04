#!/usr/bin/env bash
set -euo pipefail
if ! command -v ffmpeg >/dev/null || ! command -v ffprobe >/dev/null; then
    # Não consulte repositórios adicionais de software da imagem hospedada.
    options=(-o Acquire::Retries=2 -o Acquire::http::Timeout=15 -o Acquire::https::Timeout=15)
    ubuntu=/etc/apt/sources.list.d/ubuntu.sources
    if [[ -f "$ubuntu" ]]; then
        options+=(-o "Dir::Etc::sourcelist=$ubuntu" -o Dir::Etc::sourceparts=-)
    fi
    sudo timeout 100 apt-get "${options[@]}" update -qq
    sudo timeout 180 apt-get "${options[@]}" install -y -qq --no-install-recommends ffmpeg
fi
ffmpeg -version | sed -n '1p'
python -m pip install -r toy-experiments/v19/bancada/requirements.txt
