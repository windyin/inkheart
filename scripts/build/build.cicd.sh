#!/bin/sh

DOCKER_BUILDKIT=1

FILE="./lib/libpdfium.a"

if [ ! -f $FILE ]
then
    docker build $PWD -f docker/dockerfile.pdfium-static -o lib
fi

PACKAGE_VERSION=$(grep ^version= VERSION | cut -d'=' -f2 | tr -d '[:space:]')

#docker pull $CI_REGISTRY_IMAGE/cargo:latest || true
#docker build $PWD -f docker/dockerfile.precompiled-lib --target rust_builder --cache-from $CI_REGISTRY_IMAGE/cargo:latest --tag $CI_REGISTRY_IMAGE/cargo:latest --build-arg BUILDKIT_INLINE_CACHE=1
docker build $PWD -f docker/dockerfile.precompiled-lib --target rust_builder --tag $CI_REGISTRY_IMAGE/cargo:latest
docker push $CI_REGISTRY_IMAGE/cargo:latest

#docker pull $CI_REGISTRY_IMAGE/npm:latest || true
#docker build $PWD -f docker/dockerfile.precompiled-lib --target node_builder --cache-from $CI_REGISTRY_IMAGE/cargo:latest --cache-from $CI_REGISTRY_IMAGE/npm:latest --tag $CI_REGISTRY_IMAGE/npm:latest --build-arg BUILDKIT_INLINE_CACHE=1
docker build $PWD -f docker/dockerfile.precompiled-lib --target node_builder --tag $CI_REGISTRY_IMAGE/npm:latest
docker push $CI_REGISTRY_IMAGE/npm:latest

#docker pull $CI_REGISTRY_IMAGE:latest || true
#docker build $PWD -f docker/dockerfile.precompiled-lib --cache-from $CI_REGISTRY_IMAGE:latest --cache-from $CI_REGISTRY_IMAGE/cargo:latest --cache-from $CI_REGISTRY_IMAGE/npm:latest --tag "nobbe/inkheart:${PACKAGE_VERSION}" --tag "nobbe/inkheart:latest"  --tag $CI_REGISTRY_IMAGE:$CI_COMMIT_SHA --tag $CI_REGISTRY_IMAGE:${PACKAGE_VERSION} --tag $CI_REGISTRY_IMAGE:latest --build-arg BUILDKIT_INLINE_CACHE=1
docker build $PWD -f docker/dockerfile.precompiled-lib --tag "nobbe/inkheart:${PACKAGE_VERSION}" --tag "nobbe/inkheart:latest"  --tag $CI_REGISTRY_IMAGE:$CI_COMMIT_SHA --tag $CI_REGISTRY_IMAGE:${PACKAGE_VERSION} --tag $CI_REGISTRY_IMAGE:latest

docker push $CI_REGISTRY_IMAGE:$CI_COMMIT_SHA
docker push $CI_REGISTRY_IMAGE:${PACKAGE_VERSION}
docker push $CI_REGISTRY_IMAGE:latest

docker login -u $DOCKERHUB_USER -p $DOCKERHUB_PASSWORD $DOCKERHUB_REGISTRY

docker push nobbe/inkheart:${PACKAGE_VERSION}
docker push nobbe/inkheart:latest