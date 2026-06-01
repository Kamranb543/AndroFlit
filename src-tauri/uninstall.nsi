!macro customUnInstall
  ; Remove AndroFlit cache directory completely
  RMDir /r "$PROFILE\.androflit"
  
  ; Remove JAVA_HOME and ANDROID_HOME environment variables
  DeleteRegValue HKCU "Environment" "JAVA_HOME"
  DeleteRegValue HKCU "Environment" "ANDROID_HOME"
  
  ; Broadcast environment change
  SendMessage ${HWND_BROADCAST} ${WM_SETTINGCHANGE} 0 "STR:Environment" /TIMEOUT=5000
!macroend
