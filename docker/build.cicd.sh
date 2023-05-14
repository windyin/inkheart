#!/bin/sh

DOCKER_BUILDKIT=1

PACKAGE_VERSION=$(cat ./frontend/package.json \
  | grep version \
  | head -1 \
  | awk -F: '{ print $2 }' \
  | sed 's/[",]//g')

docker build $PWD -f docker/dockerfile.full --target pdfium_builder --cache-from $CI_REGISTRY_IMAGE/pdfium:latest --tag $CI_REGISTRY_IMAGE/pdfium:latest --build-arg BUILDKIT_INLINE_CACHE=1
docker push $CI_REGISTRY_IMAGE/pdfium:latest

docker build $PWD -f docker/dockerfile.full --target rust_builder --cache-from $CI_REGISTRY_IMAGE/cargo:latest --tag $CI_REGISTRY_IMAGE/cargo:latest --build-arg BUILDKIT_INLINE_CACHE=1
docker push $CI_REGISTRY_IMAGE/cargo:latest

docker build $PWD -f docker/dockerfile.full --target node_builder --cache-from $CI_REGISTRY_IMAGE/npm:latest --tag $CI_REGISTRY_IMAGE/npm:latest --build-arg BUILDKIT_INLINE_CACHE=1
docker push $CI_REGISTRY_IMAGE/npm:latest


docker build $PWD -f docker/dockerfile.full --cache-from $CI_REGISTRY_IMAGE/pdfium:latest --cache-from $CI_REGISTRY_IMAGE/cargo:latest --cache-from $CI_REGISTRY_IMAGE/npm:latest --cache-from $CI_REGISTRY_IMAGE:latest --tag "nobbe/inkheart:${PACKAGE_VERSION:1}" --tag "nobbe/inkheart:latest"  --tag $CI_REGISTRY_IMAGE:$CI_COMMIT_SHA --tag $CI_REGISTRY_IMAGE:latest --build-arg BUILDKIT_INLINE_CACHE=1

docker push $CI_REGISTRY_IMAGE:$CI_COMMIT_SHA
docker push $CI_REGISTRY_IMAGE:${PACKAGE_VERSION:1}
docker push $CI_REGISTRY_IMAGE:latest

docker login -u $DOCKERHUB_USER -p $DOCKERHUB_PASSWORD $DOCKERHUB_REGISTRY

docker push nobbe/inkheart:${PACKAGE_VERSION:1}
docker push nobbe/inkheart:latest