#!/bin/bash

DOCKER_BUILDKIT=1

FILE="./lib/libpdfium.a"


if [ ! -f $FILE ]
then
    docker build $PWD -f docker/dockerfile.pdfium-static -o lib -m 2g
fi

PACKAGE_VERSION=$(cat ./frontend/package.json \
  | grep version \
  | head -1 \
  | awk -F: '{ print $2 }' \
  | sed 's/[",]//g')


docker build $PWD -f docker/dockerfile.precompiled-lib -t "inkheart:${PACKAGE_VERSION:1}" -m 2g