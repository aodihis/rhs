& {
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue'

    $repo = 'https://github.com/aodihis/rhs'
    $folder = Join-Path $env:LOCALAPPDATA 'Programs\rhs'
    $version = (Invoke-RestMethod 'https://api.github.com/repos/aodihis/rhs/releases/latest').tag_name
    $name = "rhs-$version-x86_64-pc-windows-msvc"

    $temp = Join-Path ([IO.Path]::GetTempPath()) ([IO.Path]::GetRandomFileName())
    New-Item -ItemType Directory $temp | Out-Null

    try {
        Invoke-WebRequest "$repo/releases/download/$version/$name.zip" -OutFile "$temp\rhs.zip" -UseBasicParsing
        Expand-Archive "$temp\rhs.zip" $temp
        New-Item -ItemType Directory -Force $folder | Out-Null
        Copy-Item "$temp\$name\rhs.exe" $folder -Force
    }
    finally {
        Remove-Item $temp -Recurse -Force
    }

    Write-Host "Installed rhs $version in $folder"

    if (($env:Path -split ';') -notcontains $folder) {
        Write-Host "Add it to your PATH, then open a new terminal:"
        Write-Host "  [Environment]::SetEnvironmentVariable('Path', [Environment]::GetEnvironmentVariable('Path', 'User') + ';$folder', 'User')"
    }
}
