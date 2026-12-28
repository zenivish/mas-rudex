; Restart Manager also lists services reading the executable. Ask Windows
; to delete only our own file before Tauri tries to close those processes.
!macro NSIS_HOOK_PREUNINSTALL
  Push $0
  Push $1
  rudex_retry:
    System::Call 'kernel32::DeleteFileW(w "$INSTDIR\${MAINBINARYNAME}.exe") i.r0 ?e'
    Pop $1
    StrCmp $0 1 rudex_done
    StrCmp $1 2 rudex_done ; ERROR_FILE_NOT_FOUND
    IfSilent rudex_stop
    StrCmp $PassiveMode 1 rudex_stop
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "Windows belum bisa menghapus Mas Rudex (kode $1). Tutup Mas Rudex, lalu coba lagi. Jika masih gagal, mulai ulang Windows dan ulangi pencopotan." IDRETRY rudex_retry
  rudex_stop:
    SetErrorLevel 2
    Abort "Pencopotan dibatalkan. File program belum bisa dihapus (kode $1)."
  rudex_done:
    Pop $1
    Pop $0
    ClearErrors
!macroend
