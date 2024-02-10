#!/bin/sh

# Check if required environment variables are set
if [ -z "$CI_REGISTRY_IMAGE" ] || [ -z "$CI_COMMIT_SHA" ]; then
    echo "Required environment variables CI_REGISTRY_IMAGE and CI_COMMIT_SHA are not set. This script should not be run outside of a gitlab pipeline. Exiting..."
    exit 1
fi

DOCKER_BUILDKIT=1

docker pull $CI_REGISTRY_IMAGE/npm:latest || true
docker build $PWD -f docker/dockerfile --target node_builder --cache-from $CI_REGISTRY_IMAGE/cargo:latest --cache-from $CI_REGISTRY_IMAGE/npm:latest --tag $CI_REGISTRY_IMAGE/npm:latest --build-arg BUILDKIT_INLINE_CACHE=1
docker push $CI_REGISTRY_IMAGE/npm:latest

docker pull $CI_REGISTRY_IMAGE/cargo:latest || true
docker build $PWD -f docker/dockerfile --target rust_builder --cache-from $CI_REGISTRY_IMAGE/cargo:latest --tag $CI_REGISTRY_IMAGE/cargo:latest --build-arg BUILDKIT_INLINE_CACHE=1
docker push $CI_REGISTRY_IMAGE/cargo:latest

docker pull $CI_REGISTRY_IMAGE:latest || true
docker build $PWD -f docker/dockerfile --cache-from $CI_REGISTRY_IMAGE:latest --cache-from $CI_REGISTRY_IMAGE/cargo:latest --cache-from $CI_REGISTRY_IMAGE/npm:latest --tag $CI_REGISTRY_IMAGE:$CI_COMMIT_SHA --build-arg BUILDKIT_INLINE_CACHE=1
docker build $PWD -f docker/dockerfile --target export -o build