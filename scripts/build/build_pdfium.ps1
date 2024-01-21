$env:DOCKER_BUILDKIT = 1

docker build $pwd -f docker/dockerfile.pdfium-static -o lib -m 8g --no-cache
