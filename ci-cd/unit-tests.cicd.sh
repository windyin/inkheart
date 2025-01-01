#!/bin/sh

# Check if required environment variables are set
if [ -z "$CI_REGISTRY_IMAGE" ]; then
    echo "Required environment variable CI_REGISTRY_IMAGE is not set. This script should not be run outside of a gitlab pipeline. Exiting..."
    exit 1
fi

DOCKER_BUILDKIT=1

# Pull cached test layer
docker pull $CI_REGISTRY_IMAGE/cargo-test:latest || true

# Build and cache test layer
docker build $PWD -f docker/dockerfile --target test --cache-from $CI_REGISTRY_IMAGE/cargo-test:latest --tag $CI_REGISTRY_IMAGE/cargo-test:latest --build-arg BUILDKIT_INLINE_CACHE=1
docker push $CI_REGISTRY_IMAGE/cargo-test:latest

# Run tests
docker run $CI_REGISTRY_IMAGE/cargo-test:latest