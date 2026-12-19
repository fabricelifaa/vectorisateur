; Ajouts à l'installateur Windows du Vectorisateur.
; La ligne de commande (vectorisateur-cli.exe) est installée à côté de
; l'application ; son dossier est ajouté au « Path » de l'utilisateur pour
; qu'on puisse taper « vectorisateur-cli » dans n'importe quel terminal.
; La valeur est lue et écrite telle quelle dans le registre (les %VARIABLES%
; des autres entrées restent intactes), puis Windows est prévenu du changement.

!macro NSIS_HOOK_POSTINSTALL
  nsExec::Exec `powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -Command "$$k=[Microsoft.Win32.Registry]::CurrentUser.CreateSubKey('Environment'); $$p=[string]$$k.GetValue('Path','',[Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames); $$e=@($$p -split ';' | Where-Object { $$_ -and $$_.TrimEnd('\') -ne '$INSTDIR' }); $$e+='$INSTDIR'; $$k.SetValue('Path',($$e -join ';'),[Microsoft.Win32.RegistryValueKind]::ExpandString); [Environment]::SetEnvironmentVariable('VECTORISATEUR_INSTALLATION','1','User'); [Environment]::SetEnvironmentVariable('VECTORISATEUR_INSTALLATION',$$null,'User')"`
  Pop $0
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  nsExec::Exec `powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -Command "$$k=[Microsoft.Win32.Registry]::CurrentUser.CreateSubKey('Environment'); $$p=[string]$$k.GetValue('Path','',[Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames); $$e=@($$p -split ';' | Where-Object { $$_ -and $$_.TrimEnd('\') -ne '$INSTDIR' }); $$k.SetValue('Path',($$e -join ';'),[Microsoft.Win32.RegistryValueKind]::ExpandString); [Environment]::SetEnvironmentVariable('VECTORISATEUR_INSTALLATION','1','User'); [Environment]::SetEnvironmentVariable('VECTORISATEUR_INSTALLATION',$$null,'User')"`
  Pop $0
!macroend
