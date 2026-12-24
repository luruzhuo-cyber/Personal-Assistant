param([Parameter(Mandatory=$true)][string]$Installer)
$ErrorActionPreference='Stop'
if($env:GITHUB_ACTIONS -ne 'true'){throw 'This smoke test runs only inside an isolated GitHub Actions runner.'}
$target=Join-Path $env:RUNNER_TEMP 'PartnerInstallSmoke'
function Install-Partner {
  $process=Start-Process -FilePath $Installer -ArgumentList @('/S',"/D=$target") -Wait -PassThru -WindowStyle Hidden
  if($process.ExitCode -ne 0){throw "Installer returned $($process.ExitCode)"}
  if(-not(Test-Path (Join-Path $target 'Partner.exe'))){throw 'Installed executable missing'}
}
Install-Partner
$app=Start-Process -FilePath (Join-Path $target 'Partner.exe') -ArgumentList '--autostart' -PassThru -WindowStyle Hidden
Start-Sleep -Seconds 8
$app.Refresh()
if($app.HasExited){throw "Installed app exited early: $($app.ExitCode)"}
Stop-Process -Id $app.Id -ErrorAction SilentlyContinue
Start-Sleep -Seconds 2
$data=Join-Path $env:APPDATA 'io.partner.desktop'
New-Item -ItemType Directory -Force $data | Out-Null
$marker=Join-Path $data 'release-smoke-marker.txt'
'Preserve user data during reinstall' | Set-Content -Encoding utf8 $marker
Install-Partner
if(-not(Test-Path $marker)){throw 'Reinstall lost application data'}
$uninstaller=Get-ChildItem -LiteralPath $target -File | Where-Object Name -Match '^uninstall.*\.exe$' | Select-Object -First 1
if(-not $uninstaller){throw 'Uninstaller missing'}
$uninstall=Start-Process -FilePath $uninstaller.FullName -ArgumentList '/S' -Wait -PassThru -WindowStyle Hidden
for($i=0;$i -lt 10 -and (Test-Path (Join-Path $target 'Partner.exe'));$i++){Start-Sleep -Seconds 1}
if(Test-Path (Join-Path $target 'Partner.exe')){throw 'Uninstall left executable behind'}
[ordered]@{environment='Fresh hosted Windows runner with developer tools';install=$true;installed_startup=$true;same_version_reinstall_preserves_data=$true;uninstall=$true;user_data_retained_after_uninstall=(Test-Path $marker);interactive_notifications='manual validation required';autostart_login='manual validation required'} | ConvertTo-Json | Set-Content -Encoding utf8 'src-tauri/target/release/bundle/nsis/install-smoke.json'
'PASS: installed startup, reinstall data retention, uninstall'

