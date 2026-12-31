; FreeMD custom NSIS installer hooks (electron-builder: build.nsis.include)
;
; Progress page background: paper-white three-feature composition
; (阅读优化 / 多视图切换 / UML支持), bottom area reserved for the
; native install progress bar.
;
; Only the installer references this bitmap; the uninstaller is guarded out.

!ifndef BUILD_UNINSTALLER

  ; Extract the progress-page background bitmap into the plugins dir at init.
  !macro customInit
    InitPluginsDir
    File /oname=$PLUGINSDIR\freemd-progress-bg.bmp "${BUILD_RESOURCES_DIR}\installerProgressBg.bmp"
  !macroend

  ; assistedInstaller.nsh expands this macro immediately before
  ; MUI_PAGE_INSTFILES, so these callbacks bind to the install progress page only.
  !macro customPageAfterChangeDir
    !define MUI_PAGE_CUSTOMFUNCTION_SHOW "freemd.InstFilesShow"
    !define MUI_PAGE_CUSTOMFUNCTION_LEAVE "freemd.InstFilesLeave"
  !macroend

  ; Skip the per-user / per-machine selection page and force a current-user
  ; install (default dir: %LocalAppData%\Programs\<App>). The mode page Pre
  ; function reads $isForceCurrentInstall and aborts straight to the directory page.
  ; NSIS macro names are case-insensitive, so one definition satisfies both the
  ; template's `customInstallmode` guard and its `customInstallMode` insert.
  !macro customInstallMode
    StrCpy $isForceCurrentInstall "1"
  !macroend

  Function freemd.InstFilesShow
    BgImage::SetBg /FILLSCREEN "$PLUGINSDIR\freemd-progress-bg.bmp"
    BgImage::Redraw
  FunctionEnd

  Function freemd.InstFilesLeave
    BgImage::Destroy
  FunctionEnd

!endif
