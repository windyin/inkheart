<#
.SYNOPSIS
    Regression test suite for Inkheart multi-arch build
.DESCRIPTION
    Runs comprehensive tests to ensure multi-arch changes don't break existing functionality
#>

param (
    [switch]$SkipCleanup,
    [switch]$SkipARM64,
    [switch]$Verbose
)

$ErrorActionPreference = "Continue"  # Don't stop on errors, report them
$testsPassed = 0
$testsFailed = 0

function Write-TestHeader {
    param([string]$message)
    Write-Host "`n========================================" -ForegroundColor Cyan
    Write-Host $message -ForegroundColor Cyan
    Write-Host "========================================`n" -ForegroundColor Cyan
}

function Write-TestResult {
    param(
        [bool]$passed,
        [string]$message
    )
    if ($passed) {
        Write-Host "[PASS] $message" -ForegroundColor Green
        $script:testsPassed++
    } else {
        Write-Host "[FAIL] $message" -ForegroundColor Red
        $script:testsFailed++
    }
}

function Get-InkheartVersion {
    $versionContent = Get-Content "VERSION"
    $versionHash = @{}
    foreach ($line in $versionContent) {
        if ($line -match '^(.+?)=(.+)$') {
            $versionHash[$matches[1].Trim()] = $matches[2].Trim()
        }
    }
    return $versionHash["version"]
}

# Test 1: Clean build
Write-TestHeader "Test 1: Clean AMD64 Build"
try {
    if (-not $SkipCleanup) {
        Write-Host "Cleaning up Docker images and build artifacts..." -ForegroundColor Yellow
        
        # Clean build directory
        if (Test-Path ".\build") { 
            Write-Host "  Removing .\build directory..."
            Remove-Item -Recurse -Force ".\build" -ErrorAction SilentlyContinue
        }
        
        # Clean Docker (without prompting)
        Write-Host "  Running docker system prune (this may take a minute)..."
        $pruneOutput = docker system prune -af 2>&1
        Write-Host "  Docker cleanup complete"
    }
    
    Write-Host "`nBuilding AMD64 image..." -ForegroundColor Yellow
    .\scripts\build\build.ps1 docker
    
    $passed = $LASTEXITCODE -eq 0
    Write-TestResult $passed "AMD64 build completed"
} catch {
    Write-Host "Exception occurred: $_" -ForegroundColor Red
    Write-TestResult $false "AMD64 build failed: $_"
}

# Test 2: Image runs successfully
Write-TestHeader "Test 2: Run AMD64 Container"
try {
    $version = Get-InkheartVersion
    Write-Host "Using version: $version" -ForegroundColor Yellow
    
    # Stop and remove any existing test container
    Write-Host "Cleaning up any existing test containers..."
    docker stop inkheart-test 2>$null | Out-Null
    docker rm inkheart-test 2>$null | Out-Null
    
    # Create test directories if they don't exist
    $testDirs = @("test", "test-covers", "test-thumbnails")
    foreach ($dir in $testDirs) {
        if (-not (Test-Path $dir)) {
            Write-Host "Creating $dir directory..."
            New-Item -ItemType Directory -Path $dir -Force | Out-Null
        }
    }
    
    Write-Host "Starting container..." -ForegroundColor Yellow
    docker run -d -p 8080:8080 `
      -e BASIC_AUTH_USER=test `
      -e BASIC_AUTH_PASSWORD=test `
      -v ${PWD}\test:/media `
      -v ${PWD}\test-covers:/covers `
      -v ${PWD}\test-thumbnails:/thumbnails `
      --name inkheart-test `
      "inkheart:${version}"
    
    if ($LASTEXITCODE -ne 0) {
        throw "Failed to start container"
    }
    
    Write-Host "Waiting for container to start (5 seconds)..."
    Start-Sleep -Seconds 5
    
    # Check if container is running
    $containerRunning = docker ps --filter "name=inkheart-test" --format "{{.Names}}"
    if ($containerRunning -ne "inkheart-test") {
        Write-Host "Container logs:" -ForegroundColor Red
        docker logs inkheart-test
        throw "Container not running"
    }
    
    Write-Host "Testing HTTP endpoint..." -ForegroundColor Yellow
    $authHeader = "Basic " + [Convert]::ToBase64String([Text.Encoding]::ASCII.GetBytes("test:test"))
    
    try {
        $response = Invoke-WebRequest -Uri "http://localhost:8080" `
          -Headers @{Authorization=$authHeader} `
          -UseBasicParsing `
          -TimeoutSec 10
        
        $passed = $response.Content -match "<title>Inkheart</title>"
        Write-TestResult $passed "Container responds to HTTP requests"
    } catch {
        Write-Host "HTTP request failed: $_" -ForegroundColor Red
        Write-Host "Container logs:" -ForegroundColor Red
        docker logs inkheart-test
        $passed = $false
        Write-TestResult $passed "Container HTTP test failed"
    }
    
    Write-Host "Cleaning up container..."
    docker stop inkheart-test 2>$null | Out-Null
    docker rm inkheart-test 2>$null | Out-Null
    
} catch {
    Write-Host "Exception occurred: $_" -ForegroundColor Red
    Write-TestResult $false "Container test failed: $_"
    docker stop inkheart-test 2>$null | Out-Null
    docker rm inkheart-test 2>$null | Out-Null
}

# Test 3: Export artifacts
Write-TestHeader "Test 3: Export Build Artifacts"
try {
    if (Test-Path ".\build") { 
        Write-Host "Removing existing build directory..."
        Remove-Item -Recurse -Force ".\build" 
    }
    
    Write-Host "Exporting build artifacts..." -ForegroundColor Yellow
    .\scripts\build\build.ps1 export
    
    if ($LASTEXITCODE -ne 0) {
        throw "Export command failed"
    }
    
    $expectedFiles = @("inkheart", "libpdfium.so", "VERSION")
    $allPresent = $true
    
    Write-Host "Checking for expected files..."
    foreach ($file in $expectedFiles) {
        if (-not (Test-Path ".\build\$file")) {
            $allPresent = $false
            Write-Host "  [MISSING] $file" -ForegroundColor Red
        } else {
            Write-Host "  [FOUND] $file" -ForegroundColor Green
        }
    }
    
    $publicExists = Test-Path ".\build\public"
    if ($publicExists) {
        Write-Host "  [FOUND] public directory" -ForegroundColor Green
    } else {
        Write-Host "  [MISSING] public directory" -ForegroundColor Red
    }
    
    $passed = $allPresent -and $publicExists
    Write-TestResult $passed "All build artifacts exported"
} catch {
    Write-Host "Exception occurred: $_" -ForegroundColor Red
    Write-TestResult $false "Export failed: $_"
}

# Test 4: Unit tests
Write-TestHeader "Test 4: Unit Tests"
try {
    Write-Host "Running unit tests..." -ForegroundColor Yellow
    .\scripts\build\build.ps1 test
    $passed = $LASTEXITCODE -eq 0
    Write-TestResult $passed "Unit tests passed"
} catch {
    Write-Host "Exception occurred: $_" -ForegroundColor Red
    Write-TestResult $false "Unit tests failed: $_"
}

# Test 5: ARM64 build (optional)
if (-not $SkipARM64) {
    Write-TestHeader "Test 5: ARM64 Build"
    try {
        Write-Host "Installing QEMU for ARM64 emulation..." -ForegroundColor Yellow
        docker run --rm --privileged multiarch/qemu-user-static --reset -p yes 2>$null | Out-Null
        
        Write-Host "Building ARM64 image (this will take a while)..." -ForegroundColor Yellow
        .\scripts\build\build.ps1 docker linux/arm64
        $passed = $LASTEXITCODE -eq 0
        Write-TestResult $passed "ARM64 build completed"
        
        if ($passed) {
            Write-Host "  Note: ARM64 runtime test skipped (slow under emulation)" -ForegroundColor Yellow
        }
    } catch {
        Write-Host "Exception occurred: $_" -ForegroundColor Red
        Write-TestResult $false "ARM64 build failed: $_"
    }
} else {
    Write-Host "`n[SKIPPED] ARM64 tests (use without -SkipARM64 to include)" -ForegroundColor Yellow
}

# Test 6: Multi-arch build
Write-TestHeader "Test 6: Multi-Arch Build"
try {
    Write-Host "Building multi-arch image..." -ForegroundColor Yellow
    .\scripts\build\build.ps1 multiarch
    $passed = $LASTEXITCODE -eq 0
    Write-TestResult $passed "Multi-arch build completed"
} catch {
    Write-Host "Exception occurred: $_" -ForegroundColor Red
    Write-TestResult $false "Multi-arch build failed: $_"
}

# Summary
Write-Host "`n========================================"
Write-Host "Test Summary"
Write-Host "========================================"
Write-Host "Passed: $testsPassed" -ForegroundColor Green
Write-Host "Failed: $testsFailed" -ForegroundColor Red
Write-Host "========================================`n"

if ($testsFailed -eq 0) {
    Write-Host "[SUCCESS] All tests passed!" -ForegroundColor Green
    exit 0
} else {
    Write-Host "[FAILURE] Some tests failed" -ForegroundColor Red
    exit 1
}