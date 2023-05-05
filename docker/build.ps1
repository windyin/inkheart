$env:DOCKER_BUILDKIT = 1

$file="./lib/libpdfium.a"

$version = (Get-Content frontend/package.json) -join "`n" | ConvertFrom-Json | Select -ExpandProperty "version"

if(-not(Test-path $file -PathType leaf))
 {
    docker build $pwd -f docker/dockerfile.pdfium-static -o lib
 }

docker build $pwd -f docker/dockerfile.precompiled-lib -t "inkheart:${version}"