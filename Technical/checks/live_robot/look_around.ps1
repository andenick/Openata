# Looks around on a Windows PC before a test day with Ableton Live. It only reads.
#
# UNTESTED: written without a Windows PC at hand. Every step stands alone, so an error in one of them
# is written into the result and the rest goes on.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File look_around.ps1
#
# "Bypass" counts for this one start only. The one thing it writes is look_around.txt, in the folder
# from which it is started, or where -Out says. It never writes over a file that is there. Your
# Windows user name and the name of the PC are replaced. Serial numbers and licences are not read.

param([string]$Out = (Join-Path (Get-Location) 'look_around.txt'))

$lines = New-Object System.Collections.ArrayList

function Clean([string]$text) {
    if ($env:USERPROFILE) { $text = $text -ireplace [regex]::Escape($env:USERPROFILE), '%USERPROFILE%' }
    foreach ($word in @($env:USERNAME, $env:COMPUTERNAME)) {
        if ($word -and $word.Length -gt 2) { $text = $text -ireplace [regex]::Escape($word), '(name)' }
    }
    return $text
}

function Say([string]$text) { [void]$lines.Add((Clean $text)) }

function Part([string]$title, [scriptblock]$look) {
    Say ''
    Say "== $title"
    try { & $look } catch { Say "  could not be read: $($_.Exception.Message)" }
}

$settings = Join-Path $env:APPDATA 'Ableton'
$ours = 'Openata|Common ?Tone'

Part 'Windows' {
    $w = Get-CimInstance Win32_OperatingSystem
    Say "  $($w.Caption), version $($w.Version), build $($w.BuildNumber), $($w.OSArchitecture)"
    $p = Get-CimInstance Win32_Processor | Select-Object -First 1
    Say "  Processor: $($p.Name), $($p.NumberOfCores) cores"
    Say "  Memory: $([math]::Round($w.TotalVisibleMemorySize / 1MB)) GB, free $([math]::Round($w.FreePhysicalMemory / 1MB, 1)) GB"
    Get-CimInstance Win32_LogicalDisk -Filter 'DriveType=3' | ForEach-Object {
        Say "  Disk $($_.DeviceID) $([math]::Round($_.FreeSpace / 1GB)) GB free of $([math]::Round($_.Size / 1GB)) GB"
    }
}

Part 'Smart App Control (0 off, 1 on, 2 trying out)' {
    # On means that Windows may refuse files without a signature, and ours have none.
    $v = (Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\CI\Policy' -Name VerifiedAndReputablePolicyState -ErrorAction Stop).VerifiedAndReputablePolicyState
    Say "  State: $v"
}

Part 'Ableton Live, programs' {
    foreach ($top in @("$env:ProgramData\Ableton", "$env:ProgramFiles\Ableton")) {
        if (Test-Path $top) {
            Get-ChildItem $top -Directory | Where-Object { $_.Name -like 'Live*' } | ForEach-Object {
                Say "  $($_.FullName)"
                Get-ChildItem (Join-Path $_.FullName 'Program') -Filter 'Ableton Live*.exe' -ErrorAction SilentlyContinue | ForEach-Object {
                    Say "    $($_.Name)  $($_.VersionInfo.ProductVersion)"
                }
            }
        }
    }
    $running = @(Get-Process | Where-Object { $_.ProcessName -like 'Ableton Live*' })
    Say "  Running now: $($running.Count)"
}

Part 'Ableton Live, settings folders' {
    Get-ChildItem $settings -Directory | Where-Object { $_.Name -like 'Live *' } | ForEach-Object {
        $files = (Get-ChildItem (Join-Path $_.FullName 'Preferences') -File -ErrorAction SilentlyContinue | ForEach-Object { $_.Name }) -join ', '
        Say "  $($_.FullName)"
        Say "    $files"
    }
}

Part 'User Library' {
    # Live writes the place into Library.cfg: ProjectPath joined with ProjectName.
    Get-ChildItem $settings -Directory | Where-Object { $_.Name -like 'Live *' } | ForEach-Object {
        foreach ($file in @((Join-Path $_.FullName 'Preferences\Library.cfg'), (Join-Path $_.FullName 'Library.cfg'))) {
            if (Test-Path -LiteralPath $file) {
                $x = New-Object System.Xml.XmlDocument
                $x.Load($file)
                foreach ($n in $x.SelectNodes('//*[ProjectName and ProjectPath]')) {
                    if ($n.ProjectName.Value -eq 'User Library') {
                        $place = Join-Path $n.ProjectPath.Value $n.ProjectName.Value
                        Say "  $($_.Name): $place  (there: $(Test-Path -LiteralPath $place))"
                    }
                }
            }
        }
    }
    $usual = Join-Path ([Environment]::GetFolderPath('MyDocuments')) 'Ableton\User Library'
    Say "  Usual place: $usual  (there: $(Test-Path -LiteralPath $usual))"
}

Part 'What Live noted when it looked for plugins (lines about us, the last 80)' {
    Get-ChildItem $settings -Recurse -Filter 'PluginScanner.txt' -ErrorAction SilentlyContinue | ForEach-Object {
        Say "  $($_.Directory.Parent.Name), changed $($_.LastWriteTime.ToString('yyyy-MM-dd HH:mm'))"
        Select-String -LiteralPath $_.FullName -Pattern $ours | Select-Object -Last 80 | ForEach-Object { Say "    $($_.Line.Trim())" }
    }
}

Part 'Copies of our plugins and programs' {
    $script:found = 0
    foreach ($top in @("$env:CommonProgramFiles\VST3", "$env:CommonProgramFiles\CLAP", "$env:LOCALAPPDATA\Programs\Common\VST3", "$env:LOCALAPPDATA\Programs\Common\CLAP", $env:ProgramFiles, "$env:LOCALAPPDATA\Programs", $env:APPDATA)) {
        if (Test-Path $top) {
            Get-ChildItem $top -ErrorAction SilentlyContinue | Where-Object { $_.Name -match $ours } | ForEach-Object {
                $script:found++
                Say "  $($_.FullName)  $($_.LastWriteTime.ToString('yyyy-MM-dd HH:mm'))"
            }
        }
    }
    if (-not $script:found) { Say '  none' }
    foreach ($key in @('HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*')) {
        Get-ItemProperty $key -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -match $ours } | ForEach-Object {
            Say "  In Windows' list of programs: $($_.DisplayName) $($_.DisplayVersion)"
        }
    }
}

Part 'Sound' {
    Get-ChildItem 'HKLM:\SOFTWARE\ASIO' -ErrorAction SilentlyContinue | ForEach-Object { Say "  ASIO driver: $($_.PSChildName)" }
    Get-CimInstance Win32_SoundDevice | ForEach-Object { Say "  Sound device: $($_.Name) ($($_.Status))" }
    Get-CimInstance Win32_PnPSignedDriver | Where-Object { "$($_.DeviceName) $($_.Manufacturer)" -match 'Apollo|Universal Audio|Ableton|Push' } | ForEach-Object {
        Say "  Driver: $($_.DeviceName), $($_.Manufacturer), $($_.DriverVersion)"
    }
}

Part 'Energy plan' { Say "  $((powercfg /getactivescheme) -replace '.*\((.*)\).*', '$1')" }

Part 'Python' {
    foreach ($name in @('py', 'python')) {
        $c = Get-Command $name -ErrorAction SilentlyContinue
        # The python.exe in WindowsApps is only a door to the Store.
        if ($c -and $c.Source -notmatch 'WindowsApps') { Say "  ${name}: $(& $name --version 2>&1)" } else { Say "  ${name}: not there" }
    }
}

if (Test-Path -LiteralPath $Out) {
    $Out = $Out -replace '\.txt$', ('_' + (Get-Date -Format 'yyyyMMdd_HHmmss') + '.txt')
}
[IO.File]::WriteAllLines($Out, [string[]]$lines)
$lines | ForEach-Object { Write-Host $_ }
Write-Host ''
Write-Host "This is all that was read. It is in: $Out"
Write-Host 'Nothing on this PC was changed. Look it over before anybody else gets it.'
