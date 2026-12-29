# Installs the built app the way a player would, checks the Windows
# integration, then uninstalls it. Meant for CI machines.
$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot
$app = "$env:LOCALAPPDATA\Programs\Aventas Companion"
$exe = "$app\AventasCompanion.exe"
function Assert($condition, $message) { if (-not $condition) { throw $message }; Write-Host "ok  $message" }
function Running { @(Get-Process AventasCompanion -ErrorAction SilentlyContinue).Count }

# Start-Process -Wait would also wait for the app that setup relaunches.
function RunSetup($file, $arguments) {
    $process = Start-Process $file $arguments -PassThru
    $null = $process.Handle # keeps ExitCode readable after exit
    if (-not $process.WaitForExit(120000)) { throw "$file did not finish" }
    if ($process.ExitCode) { throw "$file failed with exit code $($process.ExitCode)" }
}

# A silent install is what the updater runs, so it must relaunch the app.
RunSetup "$root\dist\AventasCompanionSetup.exe" "/SILENT /NORESTART /LOG=$root\dist\install.log"
Start-Sleep 10
Assert (Test-Path $exe) "installs per user"
Assert ((Running) -eq 1) "relaunches after a silent install and keeps running"

$command = (Get-ItemProperty "HKCU:\Software\Classes\aventas\shell\open\command").'(default)'
Assert ($command -eq "`"$exe`" `"%1`"") "registers aventas:// links"

$second = Start-Process $exe "aventas://auth?code=0&state=0" -PassThru
Assert ($second.WaitForExit(10000)) "a second launch hands over and exits"
Assert ((Running) -eq 1) "only one copy runs"
Start-Sleep 2

$recap = Start-Process $exe "--recap-example" -PassThru
Start-Sleep 6
$recap.Refresh()
Assert ((-not $recap.HasExited) -and ($recap.MainWindowHandle -ne 0)) "shows the recap window"

Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$bounds = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
$picture = New-Object System.Drawing.Bitmap $bounds.Width, $bounds.Height
[System.Drawing.Graphics]::FromImage($picture).CopyFromScreen($bounds.Location, [System.Drawing.Point]::Empty, $bounds.Size)
$picture.Save("$root\dist\smoke-test.png")

$recap.Kill()
$recap.WaitForExit()
Start-Sleep 1
Assert ((Running) -eq 1) "closing the recap leaves the app running"

# An update runs setup over the open app, right after its own window is answered.
$offer = Start-Process $exe '--update 9.9.9 "- Something new"' -PassThru
Start-Sleep 6
$offer.Refresh()
Assert ((-not $offer.HasExited) -and ($offer.MainWindowHandle -ne 0)) "shows the update window"
[System.Drawing.Graphics]::FromImage($picture).CopyFromScreen($bounds.Location, [System.Drawing.Point]::Empty, $bounds.Size)
$picture.Save("$root\dist\update-window.png")
$old = @(Get-Process AventasCompanion).Id
$clock = [Diagnostics.Stopwatch]::StartNew()
RunSetup "$root\dist\AventasCompanionSetup.exe" "/SILENT /NORESTART /LOG=$root\dist\update.log"
Assert ($clock.Elapsed.TotalSeconds -lt 20) "updates without waiting for the open app ($([int]$clock.Elapsed.TotalSeconds) s)"
Start-Sleep 10
$new = @(Get-Process AventasCompanion -ErrorAction SilentlyContinue).Id
Assert (($new.Count -eq 1) -and ($new[0] -notin $old)) "updates over the running app and opens it again"

(Get-Process AventasCompanion).CloseMainWindow() | Out-Null
Start-Sleep 3
Assert ((Running) -eq 1) "closing the window keeps it in the tray"
Start-Process $exe
Start-Sleep 3
Assert ((Get-Process AventasCompanion).MainWindowHandle -ne 0) "launching again brings the window back"

RunSetup "$app\unins000.exe" "/VERYSILENT"
Start-Sleep 10
Assert ((Running) -eq 0) "uninstall closes the app"
Assert (-not (Test-Path $exe)) "uninstall removes the app"
Assert (-not (Test-Path "HKCU:\Software\Classes\aventas")) "uninstall removes the link handler"
