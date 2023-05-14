#!/bin/bash

DOCKER_BUILDKIT=1

PACKAGE_VERSION=$(cat ./frontend/package.json \
  | grep version \
  | head -1 \
  | awk -F: '{ print $2 }' \
  | sed 's/[",]//g')


docker build $PWD -f docker/dockerfile.full --tag "nobbe/inkheart:${PACKAGE_VERSION:1}" --tag "nobbe/inkheart:latest"  --tag $CI_REGISTRY_IMAGE:$CI_COMMIT_SHA --tag $CI_REGISTRY_IMAGE:latest -m 2g

docker push $CI_REGISTRY_IMAGE:$CI_COMMIT_SHA
docker push $CI_REGISTRY_IMAGE:latest
#docker push "nobbe/inkheart:${PACKAGE_VERSION:1}"
#docker push "nobbe/inkheart:latest"