#!/bin/sh

# Check if required environment variables are set
if [ -z "$CI_REGISTRY_IMAGE" ] || [ -z "$CI_COMMIT_SHA" ]; then
    echo "Required environment variables CI_REGISTRY_IMAGE and CI_COMMIT_SHA are not set. This script should not be run outside of a gitlab pipeline. Exiting..."
    exit 1
fi

# Parse arguments
IS_PREEMPTIVE=0
while getopts "p" opt; do
  case $opt in
    p) IS_PREEMPTIVE=1 ;;
    *) echo "Invalid option: -$OPTARG" >&2; exit 1 ;;
  esac
done

CACHE_SUFFIX=$([ $IS_PREEMPTIVE -eq 1 ] && echo "-preemptive" || echo "")

# Build cargo layer with cargo-chef and registry cache
docker buildx build --progress=plain $PWD -f docker/dockerfile \
  --target rust_builder \
  --cache-from type=registry,ref=$CI_REGISTRY_IMAGE/cargo${CACHE_SUFFIX}:cache \
  --cache-to type=registry,ref=$CI_REGISTRY_IMAGE/cargo${CACHE_SUFFIX}:cache,mode=max \
  --tag $CI_REGISTRY_IMAGE/cargo${CACHE_SUFFIX}:latest \
  --load

# Build npm layer with registry cache
docker buildx build $PWD -f docker/dockerfile \
  --target node_builder \
  --cache-from type=registry,ref=$CI_REGISTRY_IMAGE/npm${CACHE_SUFFIX}:cache \
  --cache-to type=registry,ref=$CI_REGISTRY_IMAGE/npm${CACHE_SUFFIX}:cache,mode=max \
  --tag $CI_REGISTRY_IMAGE/npm${CACHE_SUFFIX}:latest \
  --load

# Final build with all cache layers
# Final build with intermediate cache layers only
docker buildx build $PWD -f docker/dockerfile \
  --cache-from type=registry,ref=$CI_REGISTRY_IMAGE/cargo${CACHE_SUFFIX}:cache \
  --cache-from type=registry,ref=$CI_REGISTRY_IMAGE/npm${CACHE_SUFFIX}:cache \
  --tag $CI_REGISTRY_IMAGE:$CI_COMMIT_SHA \
  --load

# Export build artifacts (using local output)
docker buildx build $PWD -f docker/dockerfile \
  --target export \
  --cache-from type=registry,ref=$CI_REGISTRY_IMAGE/cargo${CACHE_SUFFIX}:cache \
  --cache-from type=registry,ref=$CI_REGISTRY_IMAGE/npm${CACHE_SUFFIX}:cache \
  --output type=local,dest=build