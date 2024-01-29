$env:DOCKER_BUILDKIT = 1

$file="./lib/libpdfium.a"

$properties = Get-Content "VERSION" | ForEach-Object { $_ -split '=' } | ForEach-Object { $_.Trim() }
$hashTable = @{}
for ($i = 0; $i -lt $properties.Length; $i += 2) {
    $hashTable[$properties[$i]] = $properties[$i + 1]
}

$version = $hashTable["version"]

if(-not(Test-path $file -PathType leaf))
 {
    docker build $pwd -f docker/dockerfile.pdfium-static -o lib -m 8g
 }

docker build $pwd -f docker/dockerfile.precompiled-lib -t "inkheart:${version}" -m 2g