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

    if (($env:Path -split ';') -contains $folder) {
        return
    }

    $environment = 'HKCU:\Environment'
    $path = (Get-Item $environment).GetValue('Path', '', 'DoNotExpandEnvironmentNames')
    $entries = @($path -split ';' | Where-Object { $_ })

    if ($entries -notcontains $folder) {
        $answer = ''
        try { $answer = Read-Host "Add $folder to your PATH? [y/N]" } catch {}

        if ($answer -notin 'y', 'yes') {
            Write-Host "Add $folder to your PATH to run rhs from anywhere."
            return
        }

        Set-ItemProperty $environment -Name Path -Value (($entries + $folder) -join ';') -Type ExpandString

        [Environment]::SetEnvironmentVariable('RHS_INSTALL', '1', 'User')
        [Environment]::SetEnvironmentVariable('RHS_INSTALL', $null, 'User')
    }

    $env:Path += ";$folder"
    Write-Host "rhs is on your PATH. If it is not found, open a new terminal."
}
