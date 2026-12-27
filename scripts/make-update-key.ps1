# Makes the key that signs Aventas Companion updates. Run it once, on your own
# PC. The private key never leaves this PC until you paste it into GitHub.
$ErrorActionPreference = 'Stop'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$folder = Join-Path ([Environment]::GetFolderPath('MyDocuments')) 'Aventas update key'
$private = Join-Path $folder 'aventas.key'
$public = Join-Path $folder 'aventas.pub'
$repo = 'https://github.com/Aventas-Org/Aventas-Companion/settings'

function Pause-For($words) { Write-Host ''; Read-Host $words | Out-Null }

try {
  if (Test-Path $private) {
    Write-Host 'You already have a key, so it will be used again.'
  } else {
    $work = Join-Path ([IO.Path]::GetTempPath()) ('aventas-key-' + [Guid]::NewGuid())
    New-Item -ItemType Directory -Force $work, $folder | Out-Null
    $zip = Join-Path $work 'minisign.zip'
    Write-Host 'Downloading minisign, the signing tool...'
    Invoke-WebRequest 'https://github.com/jedisct1/minisign/releases/download/0.12/minisign-0.12-win64.zip' -OutFile $zip -UseBasicParsing
    if ((Get-FileHash $zip -Algorithm SHA256).Hash -ne '37B600344E20C19314B2E82813DB2BFDCC408B77B876F7727889DBD46D539479') {
      throw 'The download is not the file we expected, so it was not used.'
    }
    Expand-Archive $zip $work
    & (Join-Path $work 'minisign-win64/x86_64/minisign.exe') -G -W -p $public -s $private | Out-Null
    if ($LASTEXITCODE -or -not (Test-Path $private)) { throw 'The key could not be made.' }
    Remove-Item $work -Recurse -Force
  }

  Write-Host ''
  Write-Host 'STEP 1 of 2: the public key'
  Write-Host 'Your browser will open GitHub. Fill in:'
  Write-Host '  Name:  AVENTAS_UPDATE_PUBLIC_KEY'
  Write-Host '  Value: press Ctrl+V (it is already copied)'
  Write-Host 'Then choose Add variable.'
  Set-Clipboard ((Get-Content $public)[-1].Trim())
  Pause-For 'Press Enter to open the page'
  Start-Process "$repo/variables/actions/new"

  Pause-For 'Once the variable is added, press Enter for step 2'
  Write-Host ''
  Write-Host 'STEP 2 of 2: the private key. Never send this one to anybody.'
  Write-Host 'Fill in:'
  Write-Host '  Name:   AVENTAS_UPDATE_SECRET_KEY'
  Write-Host '  Secret: press Ctrl+V (it is already copied)'
  Write-Host 'Then choose Add secret.'
  Set-Clipboard ((Get-Content $private) -join "`n")
  Pause-For 'Press Enter to open the page'
  Start-Process "$repo/secrets/actions/new"
  Pause-For 'Once the secret is added, press Enter to finish'
  Set-Clipboard ' '

  Write-Host ''
  Write-Host 'Done. Keep a private backup, on a USB stick for example, of this folder:'
  Write-Host "  $folder"
  Write-Host 'If the key is lost, installed copies of the app cannot update.'
} catch {
  Write-Host ''
  Write-Host "It stopped: $($_.Exception.Message)"
}
Pause-For 'Press Enter to close'
