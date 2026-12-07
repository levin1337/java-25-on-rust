[CmdletBinding()]
param(
    [Parameter(Mandatory)] [string] $InstallDir,
    [Parameter(Mandatory)] [string] $Modules,
    [string] $Version = '26.3',
    [string] $FabricProfile,
    [string] $RunDir = (Join-Path $PSScriptRoot '../target/minecraft'),
    [string] $Jvm = (Join-Path $PSScriptRoot '../target/release/jvm25-rust.exe'),
    [string] $Username = 'Player',
    [switch] $DumpStacks
)

$ErrorActionPreference = 'Stop'
$InstallDir = (Resolve-Path -LiteralPath $InstallDir).Path
$Modules = (Resolve-Path -LiteralPath $Modules).Path
$Jvm = (Resolve-Path -LiteralPath $Jvm).Path
$versionDir = Join-Path $InstallDir "versions/$Version"
$manifest = Get-Content -LiteralPath (Join-Path $versionDir "$Version.json") -Raw |
    ConvertFrom-Json
$mainClass = $manifest.mainClass
$libraries = @($manifest.libraries)
if ($FabricProfile) {
    $profile = Get-Content -LiteralPath $FabricProfile -Raw | ConvertFrom-Json
    if ($profile.inheritsFrom -ne $Version -or !$profile.mainClass) {
        throw "The Fabric profile must inherit Minecraft $Version and declare a main class."
    }
    $mainClass = $profile.mainClass
    $libraries = @($profile.libraries) + $libraries
}
$libraryDir = Join-Path $InstallDir 'libraries'
$classpath = @(foreach ($library in $libraries) {
    $allowed = !$library.rules
    foreach ($rule in $library.rules) {
        if ($rule.features -or ($rule.os.name -and $rule.os.name -ne 'windows') -or
            ($rule.os.arch -and $rule.os.arch -ne 'x86_64') -or
            ($rule.os.version -and [Environment]::OSVersion.Version -notmatch $rule.os.version)) {
            continue
        }
        $allowed = $rule.action -eq 'allow'
    }
    if (!$allowed) { continue }
    $path = $library.downloads.artifact.path
    if (!$path) {
        $group, $artifact, $revision, $classifier = $library.name -split ':', 4
        $file = "$artifact-$revision"
        if ($classifier) { $file += "-$classifier" }
        $path = "$($group.Replace('.', '/'))/$artifact/$revision/$file.jar"
    }
    (Resolve-Path -LiteralPath (Join-Path $libraryDir $path)).Path
})
$classpath += (Resolve-Path -LiteralPath (Join-Path $versionDir "$Version.jar")).Path
$assetsDir = (Resolve-Path -LiteralPath (Join-Path $InstallDir 'assets')).Path
$RunDir = (New-Item -ItemType Directory -Force -Path $RunDir).FullName
$nativesDir = Join-Path $RunDir 'natives'
$null = New-Item -ItemType Directory -Force -Path "$nativesDir/java"
$arguments = @(
    '--modules', $Modules
    '--enable-native-access=ALL-UNNAMED'
    '--add-exports', 'java.base/jdk.internal.misc=ALL-UNNAMED'
    "-Djava.library.path=$nativesDir/java"
    "-Djna.tmpdir=$nativesDir/jna"
    "-Dorg.lwjgl.system.SharedLibraryExtractPath=$nativesDir/lwjgl"
    "-Dio.netty.native.workdir=$nativesDir/netty"
    '-cp', ($classpath -join ';'), $mainClass
    '--username', $Username, '--version', $Version, '--versionType', $manifest.type
    '--gameDir', $RunDir, '--assetsDir', $assetsDir, '--assetIndex', $manifest.assetIndex.id
    '--uuid', '00000000-0000-0000-0000-000000000000', '--accessToken', '0'
    '--clientId', '0', '--xuid', '0'
)

$previousDump = $env:JVM25_DUMP
Push-Location -LiteralPath $RunDir
try {
    if ($DumpStacks) { $env:JVM25_DUMP = '1' }
    & $Jvm @arguments
    $exitCode = $LASTEXITCODE
} finally {
    $env:JVM25_DUMP = $previousDump
    Pop-Location
}
exit $exitCode
