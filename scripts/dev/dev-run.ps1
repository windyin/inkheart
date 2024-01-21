param(
    [switch]$basicauth,
    [string]$credentials = "user:password"
)

$file = "./lib/libpdfium.a"

if (-not (Test-Path $file -PathType leaf)) {
    Write-Host "Missing $file, aborting..."
    exit
}

$dockerComposeCommand = "docker-compose -f dev/docker-compose.dev.yml"

if ($basicauth) {
    $username, $password = $credentials -split ":", 2

    # Compute hash over password
    $passwordBytes = [System.Text.Encoding]::ASCII.GetBytes($password)
    $sha1 = [System.Security.Cryptography.SHA1]::Create()
    $hash = $sha1.ComputeHash($passwordBytes)

    # Had we at this point converted $hash to a hex string with, say:
    #
    #   [BitConverter]::ToString($hash).ToLower() -replace '-'
    #
    # ... we would have gotten "a94a8fe5ccb19ba61c4c0873d391e987982fbbd3"


    # Convert resulting bytes to base64
    $hashedpasswd = [convert]::ToBase64String($hash)

    $htpasswdEntry = "${username}:{SHA}${hashedpasswd}"
    $htpasswdFile = "dev/nginx/.htpasswd"

    $htpasswdEntry | Out-File -FilePath $htpasswdFile -Encoding ASCII

    # Add NGINX_CONFIG environment variable for Basic Auth
    $dockerComposeCommand += " --env-file dev/.env.basicauth"
}

$dockerComposeCommand += " watch"

Invoke-Expression $dockerComposeCommand