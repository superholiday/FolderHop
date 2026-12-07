param(
    [ValidateSet("amd64", "arm64", "all")]
    [string]$Arch = "all",
    [switch]$Fast,
    [string]$BaseImage = "docker.m.daocloud.io/library/debian:buster-slim"
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot
Push-Location $RepoRoot

try {
    docker version --format "{{.Server.Version}}" | Out-Null
    if ($LASTEXITCODE -ne 0) {
        throw "Docker Desktop is not running or unreachable. Please start Docker Desktop first."
    }

    $targets = switch ($Arch) {
        "amd64" { @(@{ Platform = "linux/amd64"; OutDir = "dist\folderhop-linux-x86_64" }) }
        "arm64" { @(@{ Platform = "linux/arm64"; OutDir = "dist\folderhop-linux-aarch64" }) }
        "all" {
            @(
                @{ Platform = "linux/amd64"; OutDir = "dist\folderhop-linux-x86_64" },
                @{ Platform = "linux/arm64"; OutDir = "dist\folderhop-linux-aarch64" }
            )
        }
    }

    $fastArg = if ($Fast) { "1" } else { "0" }
    $modeLabel = if ($Fast) { "fast/no-LTO" } else { "release/LTO" }

    foreach ($t in $targets) {
        Write-Host "==> Building $($t.Platform) [$modeLabel] (glibc 2.28 for Kylin V10 / UOS V20)..." -ForegroundColor Cyan
        New-Item -ItemType Directory -Force -Path $t.OutDir | Out-Null
        docker buildx build `
            --platform $t.Platform `
            --build-arg "BASE_IMAGE=$BaseImage" `
            --build-arg "FAST_BUILD=$fastArg" `
            -f docker/Dockerfile.linux `
            -o "type=local,dest=$($t.OutDir)" `
            .
        if ($LASTEXITCODE -ne 0) {
            throw "Build failed for $($t.Platform)"
        }
        Write-Host "    Output: $($t.OutDir)\folderhop" -ForegroundColor Green
    }
}
finally {
    Pop-Location
}
