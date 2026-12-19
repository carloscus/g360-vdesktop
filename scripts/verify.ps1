#!/usr/bin/env pwsh
# Comando de verificacion unico de g360-vdesktop.
# Ejecuta formato, lint, tests y builds en ambos targets, valida los PE,
# hace un smoke test de la app y audita el repo con la CLI global g360.

[CmdletBinding()]
param(
    [switch]$SkipSmoke
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$RepoRoot = Split-Path -Parent $PSScriptRoot
Push-Location $RepoRoot
try {
    function Write-Step {
        param([string]$Message)
        Write-Host ''
        Write-Host "==> $Message" -ForegroundColor Cyan
    }

    function Invoke-Checked {
        param(
            [Parameter(Mandatory = $true)][string]$Command,
            [Parameter(Mandatory = $true)][string[]]$Arguments
        )

        Write-Host "COMANDO: $Command $($Arguments -join ' ')" -ForegroundColor DarkGray
        & $Command @Arguments
        $code = $LASTEXITCODE
        if ($code -ne 0) {
            throw "Fallo: $Command $($Arguments -join ' ') (exit code $code)"
        }
    }

    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        throw "No se encontro cargo. Instalá Rust 1.77+ desde https://rustup.rs y agregá el directorio de cargo al PATH."
    }

    $x64Target = 'x86_64-pc-windows-msvc'
    $x86Target = 'i686-pc-windows-msvc'

    Write-Step 'Comprobando targets instalados'
    Write-Host 'COMANDO: rustup target list --installed' -ForegroundColor DarkGray
    $installedTargets = & rustup target list --installed
    if ($LASTEXITCODE -ne 0) {
        throw "Fallo: rustup target list --installed (exit code $LASTEXITCODE)"
    }
    if ($installedTargets -notcontains $x86Target) {
        throw "Falta el target $x86Target. Corré: rustup target add $x86Target"
    }

    Write-Step 'Formato'
    Invoke-Checked -Command 'cargo' -Arguments @('fmt', '--check')

    Write-Step 'Clippy'
    Invoke-Checked -Command 'cargo' -Arguments @('clippy', '--all-targets', '--', '-D', 'warnings')

    Write-Step 'Tests x64'
    Invoke-Checked -Command 'cargo' -Arguments @('test', '--offline', '--locked', '--target', $x64Target)

    Write-Step 'Tests i686'
    Invoke-Checked -Command 'cargo' -Arguments @('test', '--offline', '--locked', '--target', $x86Target)

    Write-Step 'Build release x64'
    Invoke-Checked -Command 'cargo' -Arguments @('build', '--release', '--offline', '--locked', '--target', $x64Target)

    Write-Step 'Build release i686'
    Invoke-Checked -Command 'cargo' -Arguments @('build', '--release', '--offline', '--locked', '--target', $x86Target)

    Write-Step 'Validacion PE'
    function Test-PeExecutable {
        param([string]$Path, [int]$ExpectedMachine, [int]$MaxBytes)
        if (-not (Test-Path $Path)) { throw "No existe el ejecutable: $Path" }
        $size = (Get-Item $Path).Length
        if ($size -gt $MaxBytes) { throw "$Path pesa $size bytes, mas de $MaxBytes" }
        $fs = [System.IO.File]::OpenRead((Resolve-Path $Path))
        try {
            $br = New-Object System.IO.BinaryReader($fs)
            $fs.Position = 0x3C
            $peOffset = $br.ReadInt32()
            $fs.Position = $peOffset + 4
            $machine = $br.ReadUInt16()
            $fs.Position = $peOffset + 0x18 + 68
            $subsystem = $br.ReadUInt16()
            if ($machine -ne $ExpectedMachine) { throw "${Path}: machine 0x$($machine.ToString('X')), se esperaba 0x$($ExpectedMachine.ToString('X'))" }
            if ($subsystem -ne 2) { throw "${Path}: subsystem $subsystem, se esperaba 2 (GUI)" }
            Write-Host "  OK $Path  machine=0x$($machine.ToString('X')) subsystem=$subsystem size=$size"
        } finally { $fs.Close() }
    }

    Test-PeExecutable "target\$x64Target\release\vdesktop.exe" 0x8664 300000
    Test-PeExecutable "target\$x86Target\release\vdesktop.exe" 0x14C 300000

    Write-Step 'Smoke test'
    if ($SkipSmoke) {
        Write-Host '  OMITIDO por -SkipSmoke.'
    } else {
        # Secuencial y NUNCA en paralelo: los hotkeys son GLOBALES, asi que dos
        # instancias simultaneas se chocarian entre si y darian un falso negativo.
        $smokeExes = @(
            "target\$x64Target\release\vdesktop.exe",
            "target\$x86Target\release\vdesktop.exe"
        )
        foreach ($smokeExe in $smokeExes) {
            Write-Host "COMANDO: $smokeExe --selftest" -ForegroundColor DarkGray
            $smokeOutput = & $smokeExe '--selftest' 2>&1 | Out-String
            $smokeCode = $LASTEXITCODE
            Write-Host $smokeOutput
            if ($smokeCode -ne 0) {
                throw "Fallo: $smokeExe --selftest (exit code $smokeCode)"
            }
            if ($smokeOutput -notmatch '(?m)^\s*SELFTEST ok') {
                throw "Fallo: $smokeExe --selftest no imprimo una linea 'SELFTEST ok'."
            }
        }
    }

    Write-Step 'Auditoria del ecosistema (g360 audit .)'
    $g360 = Get-Command g360 -ErrorAction SilentlyContinue
    if (-not $g360) {
        Write-Warning "AVISO: no se encontro el comando global 'g360'; se omite la auditoria del ecosistema (gate externo, no del producto). Instalalo con: npm install -g g360-cli"
    } else {
        Write-Host 'COMANDO: g360 audit .' -ForegroundColor DarkGray
        $auditOutput = & g360 audit . 2>&1 | Out-String
        $auditCode = $LASTEXITCODE
        Write-Host $auditOutput
        if ($auditCode -ne 0) {
            throw "Fallo: g360 audit . (exit code $auditCode)"
        }
        $failedLines = @(
            $auditOutput -split "`r?`n" |
                Where-Object { $_ -match 'Failed:\s*(\d+)' } |
                Where-Object { [int]$Matches[1] -gt 0 }
        )
        if ($failedLines.Count -gt 0) {
            throw "Fallo: g360 audit . reporto checks fallidos:`n$($failedLines -join "`n")"
        }
    }

    Write-Host ''
    Write-Host 'VERIFICACION OK' -ForegroundColor Green
} finally {
    Pop-Location
}
