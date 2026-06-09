!macro NSIS_HOOK_PREUNINSTALL
  ; Kill running processes to unlock files
  nsExec::Exec `taskkill /F /IM adb.exe`
  nsExec::Exec `taskkill /F /IM scrcpy.exe`
  nsExec::Exec `taskkill /F /IM java.exe`
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ; Remove AndroFlit cache directory completely
  RMDir /r "$PROFILE\.androflit"
  RMDir /r "$INSTDIR"
  RMDir /r "C:\AndroFlit"

  ; Clean up PATH and environment variables via powershell
  ExpandEnvStrings $0 "%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe"
  nsExec::Exec `"$0" -NoProfile -WindowStyle Hidden -Command "$instdir = '$INSTDIR'; $current = [Environment]::GetEnvironmentVariable('Path', 'User'); if ($current) { $paths = $current.Split(';'); $newPaths = @(); foreach ($p in $paths) { if ($p -and $p -notlike '*androflit*' -and ($instdir -eq '' -or $p -notlike '*'+$instdir+'*')) { $newPaths += $p } }; $new = $newPaths -join ';'; [Environment]::SetEnvironmentVariable('Path', $new, 'User') }; [Environment]::SetEnvironmentVariable('ANDROID_HOME', $null, 'User'); [Environment]::SetEnvironmentVariable('JAVA_HOME', $null, 'User');"`

  ; Remove JAVA_HOME and ANDROID_HOME environment variables from registry explicitly as backup
  DeleteRegValue HKCU "Environment" "JAVA_HOME"
  DeleteRegValue HKCU "Environment" "ANDROID_HOME"

  ; Broadcast environment change
  SendMessage ${HWND_BROADCAST} ${WM_SETTINGCHANGE} 0 "STR:Environment" /TIMEOUT=5000
!macroend

