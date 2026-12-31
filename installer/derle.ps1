# Kurulum programını derler. Inno Setup'ın resmi sürümünü indirir, özetini doğrular ve
# sisteme kurmadan geçici klasörden kullanır.
param(
  [Parameter(Mandatory)] [string] $Exe,
  [Parameter(Mandatory)] [string] $Version,
  [string] $Out = 'target\kurulum'
)
$ErrorActionPreference = 'Stop'
$tag, $file = 'is-6_7_4', 'innosetup-6.7.4.exe'
$sha256 = 'a549929319f9120716677c685535ca4671e4b937b5fdc87e2585f32d8eb30e8c'

$dir = Join-Path ([IO.Path]::GetTempPath()) 'easypeek-inno'
$setup = Join-Path $dir $file
New-Item -ItemType Directory -Force $dir | Out-Null
$ProgressPreference = 'SilentlyContinue'
Invoke-WebRequest "https://github.com/jrsoftware/issrc/releases/download/$tag/$file" -OutFile $setup -UseBasicParsing
if ((Get-FileHash $setup).Hash -ne $sha256) { throw "$file beklenen dosya değil" }
$options = '/PORTABLE=1', '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/CURRENTUSER', "/DIR=$dir\inno"
$p = Start-Process $setup $options -Wait -PassThru
if ($p.ExitCode) { throw "Inno Setup açılamadı: $($p.ExitCode)" }

$root = Split-Path $PSScriptRoot
$full = (Resolve-Path $Exe).Path
& "$dir\inno\ISCC.exe" /Q "/DExe=$full" "/DVersion=$Version" "/O$([IO.Path]::GetFullPath((Join-Path $root $Out)))" "$PSScriptRoot\EasyPeek.iss"
if ($LASTEXITCODE) { throw "Kurulum derlenemedi: $LASTEXITCODE" }
