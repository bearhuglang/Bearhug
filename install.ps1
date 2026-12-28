# Gets the newest bearhug for Windows.
#
#   irm https://raw.githubusercontent.com/bearhuglang/Bearhug/main/install.ps1 | iex
#
# The release goes to %LOCALAPPDATA%\bearhug, with its examples and drivers, and
# that folder is put on your path. Run it again for a newer release: what an
# older one put there is replaced. Nothing is unpacked before its SHA-256 is the
# one that the release says.
#
#   $env:BEARHUG_HOME      another place than %LOCALAPPDATA%\bearhug
#   $env:BEARHUG_VERSION   a release such as v0.1.0, and not the newest

# In a block of its own, so that nothing here stays behind in your terminal.
& {
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue'
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

    $dir = if ($env:BEARHUG_HOME) { $env:BEARHUG_HOME } else { Join-Path $env:LOCALAPPDATA 'bearhug' }
    $name = 'bearhug-windows-x86_64'
    $from = 'https://github.com/bearhuglang/Bearhug/releases'
    $from = if ($env:BEARHUG_VERSION) { "$from/download/$env:BEARHUG_VERSION" } else { "$from/latest/download" }

    $tmp = Join-Path ([IO.Path]::GetTempPath()) ('bearhug-' + [guid]::NewGuid())
    New-Item -ItemType Directory $tmp | Out-Null
    try {
        $zip = Join-Path $tmp "$name.zip"
        $sums = Join-Path $tmp 'SHA256SUMS'
        foreach ($f in $zip, $sums) {
            $url = "$from/$(Split-Path -Leaf $f)"
            try {
                Invoke-WebRequest $url -OutFile $f -UseBasicParsing
            } catch {
                throw "Could not get $url"
            }
        }
        $right = Get-Content $sums | Where-Object { ($_ -split '\s+')[1] -eq "$name.zip" } | ForEach-Object { ($_ -split '\s+')[0] }
        $got = (Get-FileHash $zip -Algorithm SHA256).Hash
        if (-not $right -or $got -ne $right) {
            throw "The download isn't the file that was released, so nothing was installed. Released: $right, downloaded: $got"
        }
        Expand-Archive $zip -DestinationPath $tmp
        New-Item -ItemType Directory -Force $dir | Out-Null
        foreach ($f in Get-ChildItem (Join-Path $tmp $name)) {
            $old = Join-Path $dir $f.Name
            if (Test-Path $old) { Remove-Item -Recurse -Force $old }
            Move-Item $f.FullName $dir
        }
    } finally {
        Remove-Item -Recurse -Force $tmp
    }

    $bearhug = Join-Path $dir 'bearhug.exe'
    Write-Host "$(& $bearhug -V) is in $dir."

    # For the terminals that are opened after this one, and for this one.
    $path = [Environment]::GetEnvironmentVariable('Path', 'User')
    if (($path -split ';') -notcontains $dir) {
        [Environment]::SetEnvironmentVariable('Path', ("$path".TrimEnd(';') + ";$dir").TrimStart(';'), 'User')
        Write-Host "That folder is on your path now."
    }
    if (($env:Path -split ';') -notcontains $dir) { $env:Path = "$env:Path;$dir" }

    # bearhug turns a program into C, so `bearhug run` needs a C compiler.
    if (-not (Get-Command gcc -ErrorAction SilentlyContinue)) {
        Write-Host ""
        Write-Host "There is no C compiler here yet, and bearhug calls gcc. This gets one:"
        Write-Host "  winget install BrechtSanders.WinLibs.POSIX.UCRT"
    }

    Write-Host ""
    Write-Host "Try it:"
    Write-Host "  bearhug hug $(Join-Path $dir 'examples\dock.bear')"
    Write-Host "  bearhug new rover"
}
