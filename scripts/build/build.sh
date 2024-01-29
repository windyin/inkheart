#!/bin/bash

DOCKER_BUILDKIT=1

FILE="./lib/libpdfium.a"


if [ ! -f $FILE ]
then
    docker build $PWD -f docker/dockerfile.pdfium-static -o lib -m 2g
fi

PACKAGE_VERSION=$(grep ^version= VERSION | cut -d'=' -f2 | tr -d '[:space:]')

docker build $PWD -f docker/dockerfile.precompiled-lib -t "inkheart:${PACKAGE_VERSION}" -m 2g