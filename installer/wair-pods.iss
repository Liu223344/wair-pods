; wair-pods installer (Inno Setup 6 or 7). Built by ..\build.ps1, which passes /DAppVersion.
#ifndef AppVersion
  #error AppVersion is not defined: build with build.ps1
#endif
; Fetched by ..\native\fetch-usbip.ps1 into ..\.build\deps.
#define UsbipSetup "USBip-0.9.8.1-x64.exe"

#ifdef TestBuild
  #define DisplayVersion "test"
#else
  #define DisplayVersion AppVersion
#endif

[Setup]
; The AppId of the C# versions (WPods 0.4.x and older), so this updates them in place.
AppId={{08E1B0A8-4D58-46F6-B9EC-006F5CC3A69F}
AppName=super-airpods
AppVersion={#AppVersion}
AppVerName=super-airpods {#DisplayVersion}
AppPublisher=super-airpods
AppPublisherURL=https://github.com/Liu223344/super-airpods
AppSupportURL=https://github.com/Liu223344/super-airpods/issues
AppUpdatesURL=https://github.com/Liu223344/super-airpods/releases
AppCopyright=Copyright (C) 2026 fpndev (rimjoeh) <rimjoeh@gmail.com>; modifications (C) 2026 Yurcek
ShowLanguageDialog=yes
VersionInfoVersion={#AppVersion}
UninstallDisplayName=super-airpods {#DisplayVersion}
UninstallDisplayIcon={app}\wair-pods.exe
DefaultDirName={autopf}\wair-pods
DisableProgramGroupPage=yes
PrivilegesRequired=admin
ArchitecturesAllowed=x64os
ArchitecturesInstallIn64BitMode=x64os
MinVersion=10.0.19041
SetupIconFile=..\crates\wair-app\assets\app.ico
WizardStyle=modern
Compression=lzma2/max
SolidCompression=yes
; Restart Manager closes only the app (this one or the C# WPods.exe) and never restarts it (it would run elevated).
; The service keeps running through the copy (see MoveServiceFilesAside); stopped by Restart Manager, it would leave
; the adapter on WinUSB.
CloseApplications=yes
CloseApplicationsFilter=wair-pods.exe,WPods.exe
RestartApplications=no
; Only NeedRestart offers a restart; a Test Mode change applies at the user's next restart.
RestartIfNeededByRun=no
SetupLogging=yes
OutputDir=..\dist
OutputBaseFilename=super-airpods

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"; LicenseFile: "TERMS.rtf"
Name: "zhcn"; MessagesFile: "Languages\ChineseSimplified.isl"; LicenseFile: "TERMS.zh-CN.rtf"
Name: "zhtw"; MessagesFile: "Languages\ChineseTraditional.isl"; LicenseFile: "TERMS.zh-TW.rtf"
Name: "ja"; MessagesFile: "compiler:Languages\Japanese.isl"; LicenseFile: "TERMS.ja-JP.rtf"
Name: "ko"; MessagesFile: "compiler:Languages\Korean.isl"; LicenseFile: "TERMS.ko-KR.rtf"
Name: "de"; MessagesFile: "compiler:Languages\German.isl"; LicenseFile: "TERMS.de-DE.rtf"
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"; LicenseFile: "TERMS.fr-FR.rtf"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"; LicenseFile: "TERMS.es-ES.rtf"
Name: "it"; MessagesFile: "compiler:Languages\Italian.isl"; LicenseFile: "TERMS.it-IT.rtf"

[CustomMessages]
en.Locale=en-US
zhcn.Locale=zh-CN
zhtw.Locale=zh-TW
ja.Locale=ja-JP
ko.Locale=ko-KR
de.Locale=de-DE
fr.Locale=fr-FR
es.Locale=es-ES
it.Locale=it-IT
en.Startup=Start super-airpods when I sign in
zhcn.Startup=登录 Windows 时启动 super-airpods
zhtw.Startup=登入 Windows 時啟動 super-airpods
ja.Startup=サインイン時に super-airpods を起動する
ko.Startup=Windows 로그인 시 super-airpods 시작
de.Startup=super-airpods bei meiner Anmeldung starten
fr.Startup=Démarrer super-airpods à ma connexion
es.Startup=Iniciar super-airpods al iniciar sesión
it.Startup=Avvia super-airpods quando accedo
en.PreparingBluetooth=Preparing Bluetooth...
zhcn.PreparingBluetooth=正在准备蓝牙……
zhtw.PreparingBluetooth=正在準備藍牙……
ja.PreparingBluetooth=Bluetooth を準備しています...
ko.PreparingBluetooth=Bluetooth 준비 중...
de.PreparingBluetooth=Bluetooth wird vorbereitet ...
fr.PreparingBluetooth=Préparation du Bluetooth...
es.PreparingBluetooth=Preparando Bluetooth...
it.PreparingBluetooth=Preparazione del Bluetooth...
en.SetupActor=Setup
zhcn.SetupActor=安装程序
zhtw.SetupActor=安裝程式
ja.SetupActor=セットアップ
ko.SetupActor=설치 프로그램
de.SetupActor=Setup
fr.SetupActor=Le programme d’installation
es.SetupActor=El instalador
it.SetupActor=Il programma di installazione
en.UninstallActor=Uninstall
zhcn.UninstallActor=卸载程序
zhtw.UninstallActor=解除安裝程式
ja.UninstallActor=アンインストール
ko.UninstallActor=제거 프로그램
de.UninstallActor=Deinstallation
fr.UninstallActor=La désinstallation
es.UninstallActor=La desinstalación
it.UninstallActor=La disinstallazione
en.UsbipStart=Could not start the USBip installer. %1
zhcn.UsbipStart=无法启动 USBip 安装程序。%1
zhtw.UsbipStart=無法啟動 USBip 安裝程式。%1
ja.UsbipStart=USBip インストーラーを起動できませんでした。%1
ko.UsbipStart=USBip 설치 프로그램을 시작할 수 없습니다. %1
de.UsbipStart=Das USBip-Installationsprogramm konnte nicht gestartet werden. %1
fr.UsbipStart=Impossible de démarrer le programme d’installation USBip. %1
es.UsbipStart=No se pudo iniciar el instalador de USBip. %1
it.UsbipStart=Impossibile avviare il programma di installazione USBip. %1
en.UsbipBlocked=USBip setup blocked (error 7). Close apps using USBip. If no other app needs the old USBip, uninstall USBip in Windows Settings > Apps, restart Windows and try again.
zhcn.UsbipBlocked=USBip 安装准备失败（错误 7）。请退出使用 USBip 的程序。确认其他软件不再需要旧版 USBip 后，在 Windows 设置的“已安装的应用”中卸载 USBip，重启后重试。
zhtw.UsbipBlocked=USBip 安裝準備失敗（錯誤 7）。請結束使用 USBip 的程式。確認其他軟體不再需要舊版 USBip 後，在 Windows 設定的「已安裝的應用程式」中解除安裝 USBip，重新啟動後再試一次。
ja.UsbipBlocked=USBip のセットアップがブロックされました（エラー 7）。USBip を使用中のアプリを終了してください。他のアプリが古い USBip を必要としないことを確認したら、Windows 設定 > アプリで USBip をアンインストールし、Windows を再起動して再試行してください。
ko.UsbipBlocked=USBip 설치가 차단되었습니다(오류 7). USBip을 사용하는 앱을 종료하세요. 다른 앱에 이전 USBip이 필요하지 않다면 Windows 설정 > 앱에서 USBip을 제거하고 Windows를 다시 시작한 뒤 재시도하세요.
de.UsbipBlocked=USBip-Setup blockiert (Fehler 7). Schließen Sie Apps, die USBip verwenden. Wenn keine andere App das alte USBip benötigt, deinstallieren Sie USBip unter Windows-Einstellungen > Apps, starten Sie Windows neu und versuchen Sie es erneut.
fr.UsbipBlocked=Installation USBip bloquée (erreur 7). Fermez les applications qui utilisent USBip. Si aucune autre application n’a besoin de l’ancien USBip, désinstallez USBip dans Paramètres Windows > Applications, redémarrez Windows et réessayez.
es.UsbipBlocked=Instalación de USBip bloqueada (error 7). Cierra las aplicaciones que usen USBip. Si ninguna otra aplicación necesita el USBip antiguo, desinstala USBip en Configuración de Windows > Aplicaciones, reinicia Windows y vuelve a intentarlo.
it.UsbipBlocked=Installazione USBip bloccata (errore 7). Chiudi le app che usano USBip. Se nessun'altra app necessita del vecchio USBip, disinstalla USBip in Impostazioni Windows > App, riavvia Windows e riprova.
en.UsbipRestart=USBip needs a restart (error 8). Restart Windows and try again.
zhcn.UsbipRestart=USBip 需要重启（错误 8）。请重启 Windows 后重试。
zhtw.UsbipRestart=USBip 需要重新啟動（錯誤 8）。請重新啟動 Windows 後再試一次。
ja.UsbipRestart=USBip には再起動が必要です（エラー 8）。Windows を再起動して再試行してください。
ko.UsbipRestart=USBip에는 다시 시작이 필요합니다(오류 8). Windows를 다시 시작한 뒤 재시도하세요.
de.UsbipRestart=USBip benötigt einen Neustart (Fehler 8). Starten Sie Windows neu und versuchen Sie es erneut.
fr.UsbipRestart=USBip nécessite un redémarrage (erreur 8). Redémarrez Windows et réessayez.
es.UsbipRestart=USBip necesita un reinicio (error 8). Reinicia Windows y vuelve a intentarlo.
it.UsbipRestart=USBip richiede un riavvio (errore 8). Riavvia Windows e riprova.
en.UsbipMissing=USBip finished but usbip.exe was not found. Check its installation folder.
zhcn.UsbipMissing=未找到 USBip 程序文件，请检查 USBip 的安装位置。
zhtw.UsbipMissing=找不到 USBip 程式檔案，請檢查 USBip 的安裝位置。
ja.UsbipMissing=USBip は完了しましたが usbip.exe が見つかりません。インストール先フォルダーを確認してください。
ko.UsbipMissing=USBip 설치가 완료되었지만 usbip.exe를 찾을 수 없습니다. 설치 폴더를 확인하세요.
de.UsbipMissing=USBip wurde abgeschlossen, aber usbip.exe wurde nicht gefunden. Prüfen Sie den Installationsordner.
fr.UsbipMissing=USBip s’est terminé mais usbip.exe est introuvable. Vérifiez son dossier d’installation.
es.UsbipMissing=USBip terminó pero no se encontró usbip.exe. Comprueba su carpeta de instalación.
it.UsbipMissing=USBip è terminato ma usbip.exe non è stato trovato. Controlla la cartella di installazione.
en.UsbipFailed=USBip installation failed (error %1).
zhcn.UsbipFailed=USBip 安装失败（错误 %1）。
zhtw.UsbipFailed=USBip 安裝失敗（錯誤 %1）。
ja.UsbipFailed=USBip のインストールに失敗しました（エラー %1）。
ko.UsbipFailed=USBip 설치에 실패했습니다(오류 %1).
de.UsbipFailed=USBip-Installation fehlgeschlagen (Fehler %1).
fr.UsbipFailed=Échec de l’installation USBip (erreur %1).
es.UsbipFailed=Error al instalar USBip (error %1).
it.UsbipFailed=Installazione USBip non riuscita (errore %1).
en.SetupLog=Setup log: %1
zhcn.SetupLog=安装日志：%1
zhtw.SetupLog=安裝記錄：%1
ja.SetupLog=セットアップログ: %1
ko.SetupLog=설치 로그: %1
de.SetupLog=Setup-Protokoll: %1
fr.SetupLog=Journal d’installation : %1
es.SetupLog=Registro de instalación: %1
it.SetupLog=Registro di installazione: %1
en.BitLockerManual=To suspend BitLocker (or Device encryption) yourself, open Windows PowerShell or Terminal as administrator and run:%nmanage-bde -protectors -disable %1 -RebootCount %2%n%nKeep your BitLocker recovery key at hand: https://aka.ms/myrecoverykey
zhcn.BitLockerManual=若要自行暂停 BitLocker（或设备加密），请以管理员身份打开 Windows PowerShell 或终端并运行：%nmanage-bde -protectors -disable %1 -RebootCount %2%n%n请备好 BitLocker 恢复密钥：https://aka.ms/myrecoverykey
zhtw.BitLockerManual=若要自行暫停 BitLocker（或裝置加密），請以系統管理員身分開啟 Windows PowerShell 或終端機並執行：%nmanage-bde -protectors -disable %1 -RebootCount %2%n%n請備妥 BitLocker 修復金鑰：https://aka.ms/myrecoverykey
ja.BitLockerManual=BitLocker（またはデバイスの暗号化）を手動で一時停止するには、管理者として Windows PowerShell またはターミナルを開き、次を実行してください:%nmanage-bde -protectors -disable %1 -RebootCount %2%n%nBitLocker 回復キーを手元に用意してください: https://aka.ms/myrecoverykey
ko.BitLockerManual=BitLocker(또는 장치 암호화)를 직접 일시 중단하려면 관리자 권한으로 Windows PowerShell 또는 터미널을 열고 다음을 실행하세요:%nmanage-bde -protectors -disable %1 -RebootCount %2%n%nBitLocker 복구 키를 준비하세요: https://aka.ms/myrecoverykey
de.BitLockerManual=Um BitLocker (oder die Geräteverschlüsselung) selbst auszusetzen, öffnen Sie Windows PowerShell oder Terminal als Administrator und führen Sie aus:%nmanage-bde -protectors -disable %1 -RebootCount %2%n%nHalten Sie Ihren BitLocker-Wiederherstellungsschlüssel bereit: https://aka.ms/myrecoverykey
fr.BitLockerManual=Pour suspendre vous-même BitLocker (ou le chiffrement de l’appareil), ouvrez Windows PowerShell ou Terminal en tant qu’administrateur et exécutez :%nmanage-bde -protectors -disable %1 -RebootCount %2%n%nGardez votre clé de récupération BitLocker à portée de main : https://aka.ms/myrecoverykey
es.BitLockerManual=Para suspender tú mismo BitLocker (o el cifrado de dispositivo), abre Windows PowerShell o Terminal como administrador y ejecuta:%nmanage-bde -protectors -disable %1 -RebootCount %2%n%nTen a mano tu clave de recuperación de BitLocker: https://aka.ms/myrecoverykey
it.BitLockerManual=Per sospendere manualmente BitLocker (o Crittografia dispositivo), apri Windows PowerShell o Terminale come amministratore ed esegui:%nmanage-bde -protectors -disable %1 -RebootCount %2%n%nTieni a portata di mano la chiave di ripristino BitLocker: https://aka.ms/myrecoverykey
en.TestModeManual=To turn Test Mode off yourself:
zhcn.TestModeManual=若要自行关闭测试模式：
zhtw.TestModeManual=若要自行關閉測試模式：
ja.TestModeManual=テストモードを手動でオフにするには:
ko.TestModeManual=테스트 모드를 직접 끄려면:
de.TestModeManual=So schalten Sie den Testmodus selbst aus:
fr.TestModeManual=Pour désactiver vous-même le mode Test :
es.TestModeManual=Para desactivar tú mismo el modo de prueba:
it.TestModeManual=Per disattivare manualmente la modalità Test:
en.TestModeCommand=Then run: bcdedit /set testsigning off%nThen restart Windows.
zhcn.TestModeCommand=然后运行：bcdedit /set testsigning off%n然后重启 Windows。
zhtw.TestModeCommand=然後執行：bcdedit /set testsigning off%n然後重新啟動 Windows。
ja.TestModeCommand=次に実行: bcdedit /set testsigning off%nその後 Windows を再起動してください。
ko.TestModeCommand=그다음 실행: bcdedit /set testsigning off%n그다음 Windows를 다시 시작하세요.
de.TestModeCommand=Dann ausführen: bcdedit /set testsigning off%nDanach Windows neu starten.
fr.TestModeCommand=Puis exécutez : bcdedit /set testsigning off%nPuis redémarrez Windows.
es.TestModeCommand=Después ejecuta: bcdedit /set testsigning off%nDespués reinicia Windows.
it.TestModeCommand=Poi esegui: bcdedit /set testsigning off%nPoi riavvia Windows.
en.TestModeConverting=Windows Test Mode was left on: BitLocker (or Device encryption) is still encrypting or decrypting drive %1. Wait until it finishes.%n%n%2
zhcn.TestModeConverting=Windows 测试模式仍保持开启：BitLocker（或设备加密）仍在加密或解密驱动器 %1。请等待完成。%n%n%2
zhtw.TestModeConverting=Windows 測試模式仍保持開啟：BitLocker（或裝置加密）仍在加密或解密磁碟機 %1。請等待完成。%n%n%2
ja.TestModeConverting=Windows テストモードはオンのままです: BitLocker（またはデバイスの暗号化）がドライブ %1 をまだ暗号化または復号化しています。完了まで待ってください。%n%n%2
ko.TestModeConverting=Windows 테스트 모드가 켜진 상태로 유지되었습니다: BitLocker(또는 장치 암호화)가 드라이브 %1을(를) 아직 암호화 또는 복호화하고 있습니다. 완료될 때까지 기다리세요.%n%n%2
de.TestModeConverting=Der Windows-Testmodus blieb eingeschaltet: BitLocker (oder die Geräteverschlüsselung) ver- oder entschlüsselt Laufwerk %1 noch. Warten Sie, bis der Vorgang abgeschlossen ist.%n%n%2
fr.TestModeConverting=Le mode Test Windows est resté activé : BitLocker (ou le chiffrement de l’appareil) chiffre ou déchiffre encore le lecteur %1. Attendez la fin de l’opération.%n%n%2
es.TestModeConverting=El modo de prueba de Windows siguió activado: BitLocker (o el cifrado de dispositivo) aún está cifrando o descifrando la unidad %1. Espera a que termine.%n%n%2
it.TestModeConverting=La modalità Test Windows è rimasta attiva: BitLocker (o Crittografia dispositivo) sta ancora crittografando o decrittografando l'unità %1. Attendi il completamento.%n%n%2
en.TestModeUnsafe=Windows Test Mode was left on: %1 could not confirm that BitLocker (or Device encryption) is off or suspended on drive %2. Turning Test Mode off while BitLocker protects the drive makes Windows ask for the BitLocker recovery key.%n%n%3
zhcn.TestModeUnsafe=Windows 测试模式仍保持开启：%1无法确认驱动器 %2 上的 BitLocker（或设备加密）已关闭或暂停。在 BitLocker 保护驱动器时关闭测试模式会让 Windows 要求输入 BitLocker 恢复密钥。%n%n%3
zhtw.TestModeUnsafe=Windows 測試模式仍保持開啟：%1無法確認磁碟機 %2 上的 BitLocker（或裝置加密）已關閉或暫停。在 BitLocker 保護磁碟機時關閉測試模式會讓 Windows 要求輸入 BitLocker 修復金鑰。%n%n%3
ja.TestModeUnsafe=Windows テストモードはオンのままです: %1はドライブ %2 の BitLocker（またはデバイスの暗号化）がオフまたは一時停止中であることを確認できませんでした。BitLocker がドライブを保護している間にテストモードをオフにすると、Windows が BitLocker 回復キーを要求します。%n%n%3
ko.TestModeUnsafe=Windows 테스트 모드가 켜진 상태로 유지되었습니다: %1이(가) 드라이브 %2의 BitLocker(또는 장치 암호화)가 꺼졌거나 일시 중단되었는지 확인하지 못했습니다. BitLocker가 드라이브를 보호하는 동안 테스트 모드를 끄면 Windows가 BitLocker 복구 키를 요구합니다.%n%n%3
de.TestModeUnsafe=Der Windows-Testmodus blieb eingeschaltet: %1 konnte nicht bestätigen, dass BitLocker (oder die Geräteverschlüsselung) auf Laufwerk %2 aus oder ausgesetzt ist. Wird der Testmodus ausgeschaltet, während BitLocker das Laufwerk schützt, fordert Windows den BitLocker-Wiederherstellungsschlüssel an.%n%n%3
fr.TestModeUnsafe=Le mode Test Windows est resté activé : %1 n’a pas pu confirmer que BitLocker (ou le chiffrement de l’appareil) est désactivé ou suspendu sur le lecteur %2. Désactiver le mode Test pendant que BitLocker protège le lecteur amène Windows à demander la clé de récupération BitLocker.%n%n%3
es.TestModeUnsafe=El modo de prueba de Windows siguió activado: %1 no pudo confirmar que BitLocker (o el cifrado de dispositivo) está desactivado o suspendido en la unidad %2. Desactivar el modo de prueba mientras BitLocker protege la unidad hace que Windows pida la clave de recuperación de BitLocker.%n%n%3
it.TestModeUnsafe=La modalità Test Windows è rimasta attiva: %1 non ha potuto confermare che BitLocker (o Crittografia dispositivo) è disattivato o sospeso sull'unità %2. Disattivare la modalità Test mentre BitLocker protegge l'unità fa sì che Windows chieda la chiave di ripristino BitLocker.%n%n%3
en.TestModeFailed=%1 could not turn Windows Test Mode off.%n%n%2
zhcn.TestModeFailed=%1无法关闭 Windows 测试模式。%n%n%2
zhtw.TestModeFailed=%1無法關閉 Windows 測試模式。%n%n%2
ja.TestModeFailed=%1は Windows テストモードをオフにできませんでした。%n%n%2
ko.TestModeFailed=%1이(가) Windows 테스트 모드를 끄지 못했습니다.%n%n%2
de.TestModeFailed=%1 konnte den Windows-Testmodus nicht ausschalten.%n%n%2
fr.TestModeFailed=%1 n’a pas pu désactiver le mode Test Windows.%n%n%2
es.TestModeFailed=%1 no pudo desactivar el modo de prueba de Windows.%n%n%2
it.TestModeFailed=%1 non ha potuto disattivare la modalità Test Windows.%n%n%2
en.TestModeDone=Windows Test Mode turns off when you restart Windows.
zhcn.TestModeDone=重启 Windows 后，Windows 测试模式将关闭。
zhtw.TestModeDone=重新啟動 Windows 後，Windows 測試模式將關閉。
ja.TestModeDone=Windows を再起動すると Windows テストモードがオフになります。
ko.TestModeDone=Windows를 다시 시작하면 Windows 테스트 모드가 꺼집니다.
de.TestModeDone=Der Windows-Testmodus wird beim Neustart von Windows ausgeschaltet.
fr.TestModeDone=Le mode Test Windows sera désactivé au redémarrage de Windows.
es.TestModeDone=El modo de prueba de Windows se desactivará al reiniciar Windows.
it.TestModeDone=La modalità Test Windows si disattiva al riavvio di Windows.
en.TestModeSuspended=BitLocker is suspended for the next 2 restarts, so restart soon. If you turn Secure Boot back on during one of them, Windows does not ask for the BitLocker recovery key.
zhcn.TestModeSuspended=BitLocker 将在接下来 2 次重启期间暂停，请尽快重启。若在其中一次重启时重新开启安全启动，Windows 不会要求输入 BitLocker 恢复密钥。
zhtw.TestModeSuspended=BitLocker 將在接下來 2 次重新啟動期間暫停，請盡快重新啟動。若在其中一次重新啟動時重新開啟安全開機，Windows 不會要求輸入 BitLocker 修復金鑰。
ja.TestModeSuspended=BitLocker は次の 2 回の再起動まで一時停止されるため、早めに再起動してください。そのいずれかでセキュアブートを再度オンにしても、Windows は BitLocker 回復キーを要求しません。
ko.TestModeSuspended=BitLocker는 다음 2회의 다시 시작 동안 일시 중단되므로 곧 다시 시작하세요. 그중 한 번에 보안 부팅을 다시 켜면 Windows가 BitLocker 복구 키를 요구하지 않습니다.
de.TestModeSuspended=BitLocker ist für die nächsten 2 Neustarts ausgesetzt; starten Sie daher bald neu. Wenn Sie bei einem davon Secure Boot wieder einschalten, fordert Windows den BitLocker-Wiederherstellungsschlüssel nicht an.
fr.TestModeSuspended=BitLocker est suspendu pour les 2 prochains redémarrages ; redémarrez donc bientôt. Si vous réactivez le démarrage sécurisé lors de l’un d’eux, Windows ne demandera pas la clé de récupération BitLocker.
es.TestModeSuspended=BitLocker está suspendido durante los próximos 2 reinicios, así que reinicia pronto. Si vuelves a activar el Arranque seguro en uno de ellos, Windows no pedirá la clave de recuperación de BitLocker.
it.TestModeSuspended=BitLocker è sospeso per i prossimi 2 riavvii, quindi riavvia presto. Se riattivi Avvio protetto durante uno di essi, Windows non chiederà la chiave di ripristino BitLocker.
en.TestModeLater=If you turn Secure Boot back on later, suspend BitLocker first, or Windows may ask for the BitLocker recovery key.
zhcn.TestModeLater=如果之后重新开启安全启动，请先暂停 BitLocker，否则 Windows 可能要求输入 BitLocker 恢复密钥。
zhtw.TestModeLater=如果之後重新開啟安全開機，請先暫停 BitLocker，否則 Windows 可能要求輸入 BitLocker 修復金鑰。
ja.TestModeLater=後でセキュアブートを再度オンにする場合は、先に BitLocker を一時停止してください。さもないと Windows が BitLocker 回復キーを要求する場合があります。
ko.TestModeLater=나중에 보안 부팅을 다시 켜려면 먼저 BitLocker를 일시 중단하세요. 그렇지 않으면 Windows가 BitLocker 복구 키를 요구할 수 있습니다.
de.TestModeLater=Wenn Sie Secure Boot später wieder einschalten, setzen Sie zuerst BitLocker aus, sonst fordert Windows möglicherweise den BitLocker-Wiederherstellungsschlüssel an.
fr.TestModeLater=Si vous réactivez le démarrage sécurisé plus tard, suspendez d’abord BitLocker, sinon Windows risque de demander la clé de récupération BitLocker.
es.TestModeLater=Si vuelves a activar el Arranque seguro más adelante, suspende primero BitLocker, o Windows podría pedir la clave de recuperación de BitLocker.
it.TestModeLater=Se riattivi Avvio protetto in seguito, sospendi prima BitLocker, altrimenti Windows potrebbe chiedere la chiave di ripristino BitLocker.
en.LeaveTitle=Leave Test Mode
zhcn.LeaveTitle=退出测试模式
zhtw.LeaveTitle=離開測試模式
ja.LeaveTitle=テストモードを終了
ko.LeaveTitle=테스트 모드 종료
de.LeaveTitle=Testmodus verlassen
fr.LeaveTitle=Quitter le mode Test
es.LeaveTitle=Salir del modo de prueba
it.LeaveTitle=Esci dalla modalità Test
en.LeaveDescription=Windows Test Mode is on. This version of super-airpods no longer needs it.
zhcn.LeaveDescription=Windows 测试模式已开启。此版本的 super-airpods 不再需要它。
zhtw.LeaveDescription=Windows 測試模式已開啟。此版本的 super-airpods 不再需要它。
ja.LeaveDescription=Windows テストモードがオンです。このバージョンの super-airpods では不要です。
ko.LeaveDescription=Windows 테스트 모드가 켜져 있습니다. 이 버전의 super-airpods에는 더 이상 필요하지 않습니다.
de.LeaveDescription=Der Windows-Testmodus ist eingeschaltet. Diese Version von super-airpods benötigt ihn nicht mehr.
fr.LeaveDescription=Le mode Test Windows est activé. Cette version de super-airpods n’en a plus besoin.
es.LeaveDescription=El modo de prueba de Windows está activado. Esta versión de super-airpods ya no lo necesita.
it.LeaveDescription=La modalità Test Windows è attiva. Questa versione di super-airpods non ne ha più bisogno.
en.LeaveBody=Older versions of WPods needed Windows Test Mode. If you tick the box, Setup turns it off after it installs super-airpods; it takes effect when you restart Windows. Leave it on if other software you use needs it.
zhcn.LeaveBody=旧版 WPods 需要 Windows 测试模式。勾选后，安装程序会在安装 super-airpods 后关闭它；重启 Windows 后生效。如果你使用的其他软件需要它，请保持开启。
zhtw.LeaveBody=舊版 WPods 需要 Windows 測試模式。勾選後，安裝程式會在安裝 super-airpods 後關閉它；重新啟動 Windows 後生效。如果你使用的其他軟體需要它，請保持開啟。
ja.LeaveBody=古い WPods では Windows テストモードが必要でした。チェックすると、セットアップは super-airpods のインストール後にテストモードをオフにします。Windows の再起動後に有効になります。他のソフトウェアが必要とする場合はオンのままにしてください。
ko.LeaveBody=이전 WPods 버전에는 Windows 테스트 모드가 필요했습니다. 선택하면 설치 프로그램이 super-airpods 설치 후 테스트 모드를 끄며, Windows를 다시 시작하면 적용됩니다. 사용하는 다른 소프트웨어에 필요하면 켜 두세요.
de.LeaveBody=Ältere WPods-Versionen benötigten den Windows-Testmodus. Wenn Sie das Kästchen aktivieren, schaltet Setup ihn nach der Installation von super-airpods aus; dies wird beim Neustart von Windows wirksam. Lassen Sie ihn eingeschaltet, wenn andere Software ihn benötigt.
fr.LeaveBody=Les anciennes versions de WPods nécessitaient le mode Test Windows. Si vous cochez la case, le programme d’installation le désactive après avoir installé super-airpods ; cela prend effet au redémarrage de Windows. Laissez-le activé si un autre logiciel en a besoin.
es.LeaveBody=Las versiones antiguas de WPods necesitaban el modo de prueba de Windows. Si marcas la casilla, el instalador lo desactiva después de instalar super-airpods; surtirá efecto al reiniciar Windows. Déjalo activado si otro software que usas lo necesita.
it.LeaveBody=Le versioni precedenti di WPods richiedevano la modalità Test Windows. Se selezioni la casella, il programma di installazione la disattiva dopo aver installato super-airpods; avrà effetto al riavvio di Windows. Lasciala attiva se un altro software che usi ne ha bisogno.
en.LeaveCheckbox=Turn Windows Test Mode off
zhcn.LeaveCheckbox=关闭 Windows 测试模式
zhtw.LeaveCheckbox=關閉 Windows 測試模式
ja.LeaveCheckbox=Windows テストモードをオフにする
ko.LeaveCheckbox=Windows 테스트 모드 끄기
de.LeaveCheckbox=Windows-Testmodus ausschalten
fr.LeaveCheckbox=Désactiver le mode Test Windows
es.LeaveCheckbox=Desactivar el modo de prueba de Windows
it.LeaveCheckbox=Disattiva la modalità Test Windows
en.SecureBootSteps=Secure Boot is off too. Setup cannot turn it back on, but you can (if your PC supports it):%n1. Click the button below to restart into your PC's firmware settings (Test Mode must be off first).%n2. Find Secure Boot (often under Boot or Security) and set it to Enabled.%n3. Save and exit.
zhcn.SecureBootSteps=安全启动也已关闭。安装程序无法重新开启它，但你可以自行开启（如果电脑支持）：%n1. 点击下方按钮重启进入电脑的固件设置（必须先关闭测试模式）。%n2. 找到安全启动（通常位于“启动”或“安全”下）并设为“已启用”。%n3. 保存并退出。
zhtw.SecureBootSteps=安全開機也已關閉。安裝程式無法重新開啟它，但你可以自行開啟（如果電腦支援）：%n1. 點擊下方按鈕重新啟動進入電腦的韌體設定（必須先關閉測試模式）。%n2. 找到安全開機（通常位於「開機」或「安全性」下）並設為「已啟用」。%n3. 儲存並結束。
ja.SecureBootSteps=セキュアブートもオフです。セットアップでは再度オンにできませんが、PC が対応していれば自分でオンにできます:%n1. 下のボタンをクリックして PC のファームウェア設定に再起動します（先にテストモードをオフにする必要があります）。%n2. セキュアブート（多くの場合 Boot または Security 内）を探し、Enabled に設定します。%n3. 保存して終了します。
ko.SecureBootSteps=보안 부팅도 꺼져 있습니다. 설치 프로그램이 다시 켤 수는 없지만 PC가 지원하면 직접 켤 수 있습니다:%n1. 아래 버튼을 클릭해 PC의 펌웨어 설정으로 다시 시작합니다(먼저 테스트 모드를 꺼야 합니다).%n2. 보안 부팅(대개 Boot 또는 Security 아래)을 찾아 Enabled로 설정합니다.%n3. 저장하고 종료합니다.
de.SecureBootSteps=Secure Boot ist ebenfalls aus. Setup kann es nicht wieder einschalten, aber Sie können es selbst tun (falls Ihr PC es unterstützt):%n1. Klicken Sie unten, um in die Firmware-Einstellungen Ihres PCs neu zu starten (der Testmodus muss zuerst aus sein).%n2. Suchen Sie Secure Boot (oft unter Boot oder Security) und setzen Sie es auf Enabled.%n3. Speichern und beenden.
fr.SecureBootSteps=Le démarrage sécurisé est aussi désactivé. Le programme d’installation ne peut pas le réactiver, mais vous pouvez le faire (si votre PC le permet) :%n1. Cliquez sur le bouton ci-dessous pour redémarrer dans les paramètres du firmware de votre PC (le mode Test doit d’abord être désactivé).%n2. Trouvez Secure Boot (souvent sous Boot ou Security) et réglez-le sur Enabled.%n3. Enregistrez et quittez.
es.SecureBootSteps=El Arranque seguro también está desactivado. El instalador no puede volver a activarlo, pero tú puedes (si tu PC lo admite):%n1. Haz clic en el botón de abajo para reiniciar en la configuración del firmware de tu PC (el modo de prueba debe estar desactivado primero).%n2. Busca Secure Boot (a menudo en Boot o Security) y ponlo en Enabled.%n3. Guarda y sal.
it.SecureBootSteps=Anche Avvio protetto è disattivato. Il programma di installazione non può riattivarlo, ma puoi farlo tu (se il PC lo supporta):%n1. Fai clic sul pulsante qui sotto per riavviare nelle impostazioni firmware del PC (la modalità Test deve essere prima disattivata).%n2. Trova Secure Boot (spesso sotto Boot o Security) e impostalo su Enabled.%n3. Salva ed esci.
en.FirmwareButton=Restart into firmware settings...
zhcn.FirmwareButton=重启进入固件设置……
zhtw.FirmwareButton=重新啟動進入韌體設定……
ja.FirmwareButton=ファームウェア設定に再起動...
ko.FirmwareButton=펌웨어 설정으로 다시 시작...
de.FirmwareButton=In Firmware-Einstellungen neu starten ...
fr.FirmwareButton=Redémarrer dans les paramètres du firmware...
es.FirmwareButton=Reiniciar en la configuración del firmware...
it.FirmwareButton=Riavvia nelle impostazioni firmware...
en.RecoveryCheckbox=I have my BitLocker recovery key or BitLocker is off
zhcn.RecoveryCheckbox=我已备好 BitLocker 恢复密钥，或 BitLocker 已关闭
zhtw.RecoveryCheckbox=我已備妥 BitLocker 修復金鑰，或 BitLocker 已關閉
ja.RecoveryCheckbox=BitLocker 回復キーを用意済み、または BitLocker はオフです
ko.RecoveryCheckbox=BitLocker 복구 키를 준비했거나 BitLocker가 꺼져 있습니다
de.RecoveryCheckbox=Ich habe meinen BitLocker-Wiederherstellungsschlüssel oder BitLocker ist aus
fr.RecoveryCheckbox=J’ai ma clé de récupération BitLocker ou BitLocker est désactivé
es.RecoveryCheckbox=Tengo mi clave de recuperación de BitLocker o BitLocker está desactivado
it.RecoveryCheckbox=Ho la chiave di ripristino BitLocker oppure BitLocker è disattivato
en.BitLockerOn=BitLocker is on for drive %1.
zhcn.BitLockerOn=驱动器 %1 已开启 BitLocker。
zhtw.BitLockerOn=磁碟機 %1 已開啟 BitLocker。
ja.BitLockerOn=ドライブ %1 で BitLocker がオンです。
ko.BitLockerOn=드라이브 %1에 BitLocker가 켜져 있습니다.
de.BitLockerOn=BitLocker ist für Laufwerk %1 eingeschaltet.
fr.BitLockerOn=BitLocker est activé sur le lecteur %1.
es.BitLockerOn=BitLocker está activado en la unidad %1.
it.BitLockerOn=BitLocker è attivo sull'unità %1.
en.BitLockerUnknown=Setup could not confirm that BitLocker is off for drive %1.
zhcn.BitLockerUnknown=安装程序无法确认驱动器 %1 上的 BitLocker 已关闭。
zhtw.BitLockerUnknown=安裝程式無法確認磁碟機 %1 上的 BitLocker 已關閉。
ja.BitLockerUnknown=セットアップはドライブ %1 の BitLocker がオフであることを確認できませんでした。
ko.BitLockerUnknown=설치 프로그램이 드라이브 %1의 BitLocker가 꺼졌는지 확인하지 못했습니다.
de.BitLockerUnknown=Setup konnte nicht bestätigen, dass BitLocker für Laufwerk %1 aus ist.
fr.BitLockerUnknown=Le programme d’installation n’a pas pu confirmer que BitLocker est désactivé sur le lecteur %1.
es.BitLockerUnknown=El instalador no pudo confirmar que BitLocker está desactivado en la unidad %1.
it.BitLockerUnknown=Il programma di installazione non ha potuto confermare che BitLocker è disattivato sull'unità %1.
en.BitLockerWarning=Turning Test Mode off and turning Secure Boot back on both change what BitLocker checks when Windows starts. Windows may then ask for your 48-digit BitLocker recovery key at the next start.%n%nGet it now from https://aka.ms/myrecoverykey (or your printout or USB key) before you continue. Setup suspends BitLocker before it changes anything, but keep the key at hand.
zhcn.BitLockerWarning=关闭测试模式和重新开启安全启动都会改变 BitLocker 在 Windows 启动时检查的内容。Windows 可能在下次启动时要求输入 48 位 BitLocker 恢复密钥。%n%n继续前，请从 https://aka.ms/myrecoverykey（或你的打印件、U 盘）获取密钥。安装程序会在更改前暂停 BitLocker，但请备好密钥。
zhtw.BitLockerWarning=關閉測試模式和重新開啟安全開機都會改變 BitLocker 在 Windows 啟動時檢查的內容。Windows 可能在下次啟動時要求輸入 48 位 BitLocker 修復金鑰。%n%n繼續前，請從 https://aka.ms/myrecoverykey（或你的列印本、USB 隨身碟）取得金鑰。安裝程式會在變更前暫停 BitLocker，但請備妥金鑰。
ja.BitLockerWarning=テストモードをオフにすることとセキュアブートを再度オンにすることは、どちらも Windows 起動時に BitLocker が確認する内容を変更します。次回起動時に Windows が 48 桁の BitLocker 回復キーを要求する場合があります。%n%n続行前に https://aka.ms/myrecoverykey（または印刷物や USB キー）から入手してください。セットアップは変更前に BitLocker を一時停止しますが、キーは手元に用意してください。
ko.BitLockerWarning=테스트 모드 끄기와 보안 부팅 다시 켜기는 모두 Windows 시작 시 BitLocker가 확인하는 내용을 변경합니다. 다음 시작 시 Windows가 48자리 BitLocker 복구 키를 요구할 수 있습니다.%n%n계속하기 전에 https://aka.ms/myrecoverykey(또는 인쇄물이나 USB 키)에서 키를 확보하세요. 설치 프로그램이 변경 전에 BitLocker를 일시 중단하지만 키는 준비해 두세요.
de.BitLockerWarning=Das Ausschalten des Testmodus und das Wiedereinschalten von Secure Boot ändern beide, was BitLocker beim Start von Windows prüft. Windows kann beim nächsten Start Ihren 48-stelligen BitLocker-Wiederherstellungsschlüssel anfordern.%n%nHolen Sie ihn jetzt von https://aka.ms/myrecoverykey (oder Ihrem Ausdruck oder USB-Schlüssel), bevor Sie fortfahren. Setup setzt BitLocker vor Änderungen aus, halten Sie den Schlüssel aber bereit.
fr.BitLockerWarning=Désactiver le mode Test et réactiver le démarrage sécurisé modifient tous deux ce que BitLocker vérifie au démarrage de Windows. Windows peut alors demander votre clé de récupération BitLocker à 48 chiffres au prochain démarrage.%n%nRécupérez-la maintenant sur https://aka.ms/myrecoverykey (ou votre copie imprimée ou clé USB) avant de continuer. Le programme d’installation suspend BitLocker avant toute modification, mais gardez la clé à portée de main.
es.BitLockerWarning=Desactivar el modo de prueba y volver a activar el Arranque seguro cambian lo que BitLocker comprueba al iniciar Windows. Windows podría pedir tu clave de recuperación de BitLocker de 48 dígitos en el próximo inicio.%n%nObténla ahora en https://aka.ms/myrecoverykey (o tu copia impresa o llave USB) antes de continuar. El instalador suspende BitLocker antes de cambiar nada, pero ten la clave a mano.
it.BitLockerWarning=Disattivare la modalità Test e riattivare Avvio protetto cambia ciò che BitLocker controlla all'avvio di Windows. Windows potrebbe quindi chiedere la chiave di ripristino BitLocker di 48 cifre al prossimo avvio.%n%nRecuperala ora da https://aka.ms/myrecoverykey (o dalla stampa o chiavetta USB) prima di continuare. Il programma di installazione sospende BitLocker prima di modificare qualcosa, ma tieni la chiave a portata di mano.
en.FirmwareConfirm=Restart into your PC's firmware settings now?%n%nSave your work first. Setup closes without updating super-airpods; run it again after Windows starts.
zhcn.FirmwareConfirm=现在重启进入电脑的固件设置？%n%n请先保存工作。安装程序将关闭且不更新 super-airpods；Windows 启动后请再次运行。
zhtw.FirmwareConfirm=現在重新啟動進入電腦的韌體設定？%n%n請先儲存工作。安裝程式將關閉且不更新 super-airpods；Windows 啟動後請再次執行。
ja.FirmwareConfirm=今すぐ PC のファームウェア設定に再起動しますか?%n%n先に作業を保存してください。セットアップは super-airpods を更新せずに終了します。Windows 起動後にもう一度実行してください。
ko.FirmwareConfirm=지금 PC의 펌웨어 설정으로 다시 시작할까요?%n%n먼저 작업을 저장하세요. 설치 프로그램은 super-airpods를 업데이트하지 않고 종료됩니다. Windows가 시작한 뒤 다시 실행하세요.
de.FirmwareConfirm=Jetzt in die Firmware-Einstellungen Ihres PCs neu starten?%n%nSpeichern Sie zuerst Ihre Arbeit. Setup wird beendet, ohne super-airpods zu aktualisieren; führen Sie es nach dem Start von Windows erneut aus.
fr.FirmwareConfirm=Redémarrer maintenant dans les paramètres du firmware de votre PC ?%n%nEnregistrez d’abord votre travail. Le programme d’installation se ferme sans mettre à jour super-airpods ; relancez-le après le démarrage de Windows.
es.FirmwareConfirm=¿Reiniciar ahora en la configuración del firmware de tu PC?%n%nGuarda primero tu trabajo. El instalador se cierra sin actualizar super-airpods; vuelve a ejecutarlo después de que Windows se inicie.
it.FirmwareConfirm=Riavviare ora nelle impostazioni firmware del PC?%n%nSalva prima il lavoro. Il programma di installazione si chiude senza aggiornare super-airpods; eseguilo di nuovo dopo l'avvio di Windows.
en.FirmwareTestMode=Setup turns Test Mode off before the restart.
zhcn.FirmwareTestMode=安装程序会在重启前关闭测试模式。
zhtw.FirmwareTestMode=安裝程式會在重新啟動前關閉測試模式。
ja.FirmwareTestMode=セットアップは再起動前にテストモードをオフにします。
ko.FirmwareTestMode=설치 프로그램이 다시 시작 전에 테스트 모드를 끕니다.
de.FirmwareTestMode=Setup schaltet den Testmodus vor dem Neustart aus.
fr.FirmwareTestMode=Le programme d’installation désactive le mode Test avant le redémarrage.
es.FirmwareTestMode=El instalador desactiva el modo de prueba antes del reinicio.
it.FirmwareTestMode=Il programma di installazione disattiva la modalità Test prima del riavvio.
en.FirmwareSuspend=Setup suspends BitLocker for the restart, but keep your BitLocker recovery key at hand.
zhcn.FirmwareSuspend=安装程序会为此次重启暂停 BitLocker，但请备好 BitLocker 恢复密钥。
zhtw.FirmwareSuspend=安裝程式會為此次重新啟動暫停 BitLocker，但請備妥 BitLocker 修復金鑰。
ja.FirmwareSuspend=セットアップは再起動のため BitLocker を一時停止しますが、BitLocker 回復キーは手元に用意してください。
ko.FirmwareSuspend=설치 프로그램이 다시 시작을 위해 BitLocker를 일시 중단하지만 BitLocker 복구 키를 준비해 두세요.
de.FirmwareSuspend=Setup setzt BitLocker für den Neustart aus, halten Sie aber Ihren BitLocker-Wiederherstellungsschlüssel bereit.
fr.FirmwareSuspend=Le programme d’installation suspend BitLocker pour le redémarrage, mais gardez votre clé de récupération BitLocker à portée de main.
es.FirmwareSuspend=El instalador suspende BitLocker para el reinicio, pero ten a mano tu clave de recuperación de BitLocker.
it.FirmwareSuspend=Il programma di installazione sospende BitLocker per il riavvio, ma tieni a portata di mano la chiave di ripristino BitLocker.
en.FirmwareUnsafe=Setup did not restart: it could not confirm that BitLocker (or Device encryption) is off or suspended on drive %1. Turning Secure Boot back on while BitLocker protects the drive makes Windows ask for the BitLocker recovery key.%n%n%2
zhcn.FirmwareUnsafe=安装程序未重启：无法确认驱动器 %1 上的 BitLocker（或设备加密）已关闭或暂停。在 BitLocker 保护驱动器时重新开启安全启动会让 Windows 要求输入 BitLocker 恢复密钥。%n%n%2
zhtw.FirmwareUnsafe=安裝程式未重新啟動：無法確認磁碟機 %1 上的 BitLocker（或裝置加密）已關閉或暫停。在 BitLocker 保護磁碟機時重新開啟安全開機會讓 Windows 要求輸入 BitLocker 修復金鑰。%n%n%2
ja.FirmwareUnsafe=セットアップは再起動しませんでした: ドライブ %1 の BitLocker（またはデバイスの暗号化）がオフまたは一時停止中であることを確認できませんでした。BitLocker がドライブを保護している間にセキュアブートを再度オンにすると、Windows が BitLocker 回復キーを要求します。%n%n%2
ko.FirmwareUnsafe=설치 프로그램이 다시 시작하지 않았습니다: 드라이브 %1의 BitLocker(또는 장치 암호화)가 꺼졌거나 일시 중단되었는지 확인하지 못했습니다. BitLocker가 드라이브를 보호하는 동안 보안 부팅을 다시 켜면 Windows가 BitLocker 복구 키를 요구합니다.%n%n%2
de.FirmwareUnsafe=Setup hat nicht neu gestartet: Es konnte nicht bestätigen, dass BitLocker (oder die Geräteverschlüsselung) auf Laufwerk %1 aus oder ausgesetzt ist. Wird Secure Boot wieder eingeschaltet, während BitLocker das Laufwerk schützt, fordert Windows den BitLocker-Wiederherstellungsschlüssel an.%n%n%2
fr.FirmwareUnsafe=Le programme d’installation n’a pas redémarré : il n’a pas pu confirmer que BitLocker (ou le chiffrement de l’appareil) est désactivé ou suspendu sur le lecteur %1. Réactiver le démarrage sécurisé pendant que BitLocker protège le lecteur amène Windows à demander la clé de récupération BitLocker.%n%n%2
es.FirmwareUnsafe=El instalador no reinició: no pudo confirmar que BitLocker (o el cifrado de dispositivo) está desactivado o suspendido en la unidad %1. Volver a activar el Arranque seguro mientras BitLocker protege la unidad hace que Windows pida la clave de recuperación de BitLocker.%n%n%2
it.FirmwareUnsafe=Il programma di installazione non ha riavviato: non ha potuto confermare che BitLocker (o Crittografia dispositivo) è disattivato o sospeso sull'unità %1. Riattivare Avvio protetto mentre BitLocker protegge l'unità fa sì che Windows chieda la chiave di ripristino BitLocker.%n%n%2
en.FirmwareFailed=Setup could not restart into the firmware settings (error %1). Your PC may not support it.
zhcn.FirmwareFailed=安装程序无法重启进入固件设置（错误 %1）。你的电脑可能不支持此功能。
zhtw.FirmwareFailed=安裝程式無法重新啟動進入韌體設定（錯誤 %1）。你的電腦可能不支援此功能。
ja.FirmwareFailed=セットアップはファームウェア設定に再起動できませんでした（エラー %1）。PC が対応していない可能性があります。
ko.FirmwareFailed=설치 프로그램이 펌웨어 설정으로 다시 시작하지 못했습니다(오류 %1). PC가 지원하지 않을 수 있습니다.
de.FirmwareFailed=Setup konnte nicht in die Firmware-Einstellungen neu starten (Fehler %1). Ihr PC unterstützt dies möglicherweise nicht.
fr.FirmwareFailed=Le programme d’installation n’a pas pu redémarrer dans les paramètres du firmware (erreur %1). Votre PC ne le prend peut-être pas en charge.
es.FirmwareFailed=El instalador no pudo reiniciar en la configuración del firmware (error %1). Puede que tu PC no lo admita.
it.FirmwareFailed=Il programma di installazione non ha potuto riavviare nelle impostazioni firmware (errore %1). Il PC potrebbe non supportarlo.
en.BluetoothTitle=Bluetooth
zhcn.BluetoothTitle=蓝牙
zhtw.BluetoothTitle=藍牙
ja.BluetoothTitle=Bluetooth
ko.BluetoothTitle=Bluetooth
de.BluetoothTitle=Bluetooth
fr.BluetoothTitle=Bluetooth
es.BluetoothTitle=Bluetooth
it.BluetoothTitle=Bluetooth
en.BluetoothDescription=What happens to your Bluetooth.
zhcn.BluetoothDescription=你的蓝牙会发生什么变化。
zhtw.BluetoothDescription=你的藍牙會發生什麼變化。
ja.BluetoothDescription=Bluetooth に何が起こるか。
ko.BluetoothDescription=Bluetooth에 일어나는 변경 사항입니다.
de.BluetoothDescription=Was mit Ihrem Bluetooth geschieht.
fr.BluetoothDescription=Ce qui arrive à votre Bluetooth.
es.BluetoothDescription=Qué ocurre con tu Bluetooth.
it.BluetoothDescription=Cosa succede al tuo Bluetooth.
en.BluetoothBody=super-airpods works through your PC's Bluetooth. Your other Bluetooth devices (headphones, speakers, mice, keyboards, controllers) keep working as before, and you don't need to pair them again.%n%nWhile Setup runs, Bluetooth turns off for a short while, and your USB devices (including keyboard and mouse) may disconnect for a moment. If Setup asks you to restart Windows, Bluetooth comes back after the restart.%n%nIf something goes wrong, or when you uninstall super-airpods, your Bluetooth goes back to how it was before.%n%nIncludes usbip-win2 (c) 2021-2026 Vadym Hrynchyshyn, BSD 2-Clause License
zhcn.BluetoothBody=super-airpods 通过电脑的蓝牙工作。其他蓝牙设备（耳机、扬声器、鼠标、键盘、手柄）仍照常使用，无需重新配对。%n%n安装期间，蓝牙会短暂关闭，USB 设备（包括键盘和鼠标）可能短暂断开。如果安装程序要求重启 Windows，蓝牙会在重启后恢复。%n%n如果出现问题，或卸载 super-airpods 时，蓝牙会恢复到之前的状态。%n%n包含 usbip-win2 (c) 2021-2026 Vadym Hrynchyshyn，BSD 2-Clause 许可证
zhtw.BluetoothBody=super-airpods 透過電腦的藍牙運作。其他藍牙裝置（耳機、喇叭、滑鼠、鍵盤、控制器）仍照常使用，無需重新配對。%n%n安裝期間，藍牙會短暫關閉，USB 裝置（包括鍵盤和滑鼠）可能短暫中斷連線。如果安裝程式要求重新啟動 Windows，藍牙會在重新啟動後恢復。%n%n如果發生問題，或解除安裝 super-airpods 時，藍牙會恢復到之前的狀態。%n%n包含 usbip-win2 (c) 2021-2026 Vadym Hrynchyshyn，BSD 2-Clause 授權
ja.BluetoothBody=super-airpods は PC の Bluetooth を通じて動作します。他の Bluetooth デバイス（ヘッドホン、スピーカー、マウス、キーボード、コントローラー）はこれまでどおり使え、再ペアリングは不要です。%n%nセットアップ中、Bluetooth は短時間オフになり、USB デバイス（キーボードやマウスを含む）が一瞬切断される場合があります。Windows の再起動を求められた場合、Bluetooth は再起動後に戻ります。%n%n問題が起きた場合、または super-airpods をアンインストールすると、Bluetooth は以前の状態に戻ります。%n%nusbip-win2 (c) 2021-2026 Vadym Hrynchyshyn、BSD 2-Clause ライセンスを含みます
ko.BluetoothBody=super-airpods는 PC의 Bluetooth를 통해 작동합니다. 다른 Bluetooth 장치(헤드폰, 스피커, 마우스, 키보드, 컨트롤러)는 이전처럼 계속 작동하며 다시 페어링할 필요가 없습니다.%n%n설치 중 Bluetooth가 잠시 꺼지고 USB 장치(키보드와 마우스 포함)가 순간적으로 연결 해제될 수 있습니다. Windows 다시 시작을 요청하면 Bluetooth는 다시 시작 후 복구됩니다.%n%n문제가 발생하거나 super-airpods를 제거하면 Bluetooth는 이전 상태로 돌아갑니다.%n%nusbip-win2 (c) 2021-2026 Vadym Hrynchyshyn, BSD 2-Clause 라이선스 포함
de.BluetoothBody=super-airpods arbeitet über das Bluetooth Ihres PCs. Ihre anderen Bluetooth-Geräte (Kopfhörer, Lautsprecher, Mäuse, Tastaturen, Controller) funktionieren wie bisher weiter und müssen nicht neu gekoppelt werden.%n%nWährend Setup läuft, wird Bluetooth kurz ausgeschaltet, und Ihre USB-Geräte (einschließlich Tastatur und Maus) können kurz getrennt werden. Wenn Setup einen Neustart von Windows verlangt, kehrt Bluetooth danach zurück.%n%nWenn etwas schiefgeht oder Sie super-airpods deinstallieren, wird Bluetooth wie zuvor wiederhergestellt.%n%nEnthält usbip-win2 (c) 2021-2026 Vadym Hrynchyshyn, BSD-2-Clause-Lizenz
fr.BluetoothBody=super-airpods fonctionne via le Bluetooth de votre PC. Vos autres appareils Bluetooth (casques, enceintes, souris, claviers, manettes) continuent de fonctionner comme avant, sans nouvel appairage.%n%nPendant l’installation, Bluetooth se désactive brièvement et vos appareils USB (y compris clavier et souris) peuvent se déconnecter un instant. Si le programme d’installation demande de redémarrer Windows, Bluetooth revient après le redémarrage.%n%nEn cas de problème, ou lorsque vous désinstallez super-airpods, votre Bluetooth revient à son état précédent.%n%nInclut usbip-win2 (c) 2021-2026 Vadym Hrynchyshyn, licence BSD 2-Clause
es.BluetoothBody=super-airpods funciona a través del Bluetooth de tu PC. Tus otros dispositivos Bluetooth (auriculares, altavoces, ratones, teclados, mandos) siguen funcionando como antes y no necesitas volver a emparejarlos.%n%nDurante la instalación, Bluetooth se desactiva brevemente y tus dispositivos USB (incluidos teclado y ratón) pueden desconectarse un momento. Si el instalador pide reiniciar Windows, Bluetooth vuelve después del reinicio.%n%nSi algo sale mal, o al desinstalar super-airpods, tu Bluetooth vuelve a su estado anterior.%n%nIncluye usbip-win2 (c) 2021-2026 Vadym Hrynchyshyn, licencia BSD 2-Clause
it.BluetoothBody=super-airpods funziona tramite il Bluetooth del PC. Gli altri dispositivi Bluetooth (cuffie, altoparlanti, mouse, tastiere, controller) continuano a funzionare come prima e non devi riassociarli.%n%nDurante l'installazione, Bluetooth si disattiva brevemente e i dispositivi USB (inclusi tastiera e mouse) potrebbero disconnettersi per un momento. Se il programma di installazione chiede di riavviare Windows, Bluetooth torna dopo il riavvio.%n%nSe qualcosa va storto, o quando disinstalli super-airpods, il Bluetooth torna allo stato precedente.%n%nInclude usbip-win2 (c) 2021-2026 Vadym Hrynchyshyn, licenza BSD 2-Clause
en.AdapterWarning=Warning: your PC's Bluetooth adapter isn't connected over USB, so super-airpods can't work with it (error B3). A USB Bluetooth adapter, such as a small USB dongle, works.
zhcn.AdapterWarning=警告：电脑的蓝牙适配器不是通过 USB 连接，super-airpods 无法使用它（错误 B3）。请使用 USB 蓝牙适配器，例如小型 USB 蓝牙接收器。
zhtw.AdapterWarning=警告：電腦的藍牙介面卡不是透過 USB 連線，super-airpods 無法使用它（錯誤 B3）。請使用 USB 藍牙介面卡，例如小型 USB 藍牙接收器。
ja.AdapterWarning=警告: PC の Bluetooth アダプターは USB 経由で接続されていないため、super-airpods では使用できません（エラー B3）。小型 USB ドングルなどの USB Bluetooth アダプターを使用してください。
ko.AdapterWarning=경고: PC의 Bluetooth 어댑터가 USB로 연결되지 않아 super-airpods에서 사용할 수 없습니다(오류 B3). 소형 USB 동글 같은 USB Bluetooth 어댑터를 사용하세요.
de.AdapterWarning=Warnung: Der Bluetooth-Adapter Ihres PCs ist nicht über USB verbunden, daher kann super-airpods ihn nicht verwenden (Fehler B3). Ein USB-Bluetooth-Adapter, etwa ein kleiner USB-Dongle, funktioniert.
fr.AdapterWarning=Avertissement : l’adaptateur Bluetooth de votre PC n’est pas connecté en USB, super-airpods ne peut donc pas l’utiliser (erreur B3). Un adaptateur Bluetooth USB, comme un petit dongle USB, fonctionne.
es.AdapterWarning=Aviso: el adaptador Bluetooth de tu PC no está conectado por USB, así que super-airpods no puede usarlo (error B3). Un adaptador Bluetooth USB, como un pequeño dongle USB, funciona.
it.AdapterWarning=Avviso: l'adattatore Bluetooth del PC non è collegato via USB, quindi super-airpods non può usarlo (errore B3). Un adattatore Bluetooth USB, come un piccolo dongle USB, funziona.
en.RemovingDrivers=Removing the drivers older versions of WPods used...
zhcn.RemovingDrivers=正在移除旧版 WPods 使用的驱动程序……
zhtw.RemovingDrivers=正在移除舊版 WPods 使用的驅動程式……
ja.RemovingDrivers=古い WPods が使用していたドライバーを削除しています...
ko.RemovingDrivers=이전 WPods 버전이 사용하던 드라이버 제거 중...
de.RemovingDrivers=Treiber älterer WPods-Versionen werden entfernt ...
fr.RemovingDrivers=Suppression des pilotes utilisés par les anciennes versions de WPods...
es.RemovingDrivers=Quitando los controladores que usaban las versiones antiguas de WPods...
it.RemovingDrivers=Rimozione dei driver usati dalle versioni precedenti di WPods...
en.DriversStartFailed=Setup could not start removing the drivers older versions of WPods used: %1%n%nRun Setup again to retry.
zhcn.DriversStartFailed=安装程序无法开始移除旧版 WPods 使用的驱动程序：%1%n%n请再次运行安装程序重试。
zhtw.DriversStartFailed=安裝程式無法開始移除舊版 WPods 使用的驅動程式：%1%n%n請再次執行安裝程式重試。
ja.DriversStartFailed=セットアップは古い WPods が使用していたドライバーの削除を開始できませんでした: %1%n%nセットアップをもう一度実行して再試行してください。
ko.DriversStartFailed=설치 프로그램이 이전 WPods 버전이 사용하던 드라이버 제거를 시작하지 못했습니다: %1%n%n설치 프로그램을 다시 실행해 재시도하세요.
de.DriversStartFailed=Setup konnte das Entfernen der Treiber älterer WPods-Versionen nicht starten: %1%n%nFühren Sie Setup erneut aus, um es wieder zu versuchen.
fr.DriversStartFailed=Le programme d’installation n’a pas pu commencer à supprimer les pilotes des anciennes versions de WPods : %1%n%nRelancez le programme d’installation pour réessayer.
es.DriversStartFailed=El instalador no pudo empezar a quitar los controladores de las versiones antiguas de WPods: %1%n%nVuelve a ejecutar el instalador para reintentarlo.
it.DriversStartFailed=Il programma di installazione non ha potuto iniziare a rimuovere i driver delle versioni precedenti di WPods: %1%n%nEsegui di nuovo il programma di installazione per riprovare.
en.DriversFailed=Setup could not remove all the drivers older versions of WPods used (error %1). Run Setup again to retry. Details are in the setup log:%n%2
zhcn.DriversFailed=安装程序未能移除旧版 WPods 使用的全部驱动程序（错误 %1）。请再次运行安装程序重试。详情见安装日志：%n%2
zhtw.DriversFailed=安裝程式未能移除舊版 WPods 使用的全部驅動程式（錯誤 %1）。請再次執行安裝程式重試。詳情見安裝記錄：%n%2
ja.DriversFailed=セットアップは古い WPods が使用していたドライバーをすべて削除できませんでした（エラー %1）。セットアップをもう一度実行して再試行してください。詳細はセットアップログにあります:%n%2
ko.DriversFailed=설치 프로그램이 이전 WPods 버전이 사용하던 드라이버를 모두 제거하지 못했습니다(오류 %1). 설치 프로그램을 다시 실행해 재시도하세요. 자세한 내용은 설치 로그에 있습니다:%n%2
de.DriversFailed=Setup konnte nicht alle Treiber älterer WPods-Versionen entfernen (Fehler %1). Führen Sie Setup erneut aus. Details stehen im Setup-Protokoll:%n%2
fr.DriversFailed=Le programme d’installation n’a pas pu supprimer tous les pilotes des anciennes versions de WPods (erreur %1). Relancez-le pour réessayer. Les détails sont dans le journal d’installation :%n%2
es.DriversFailed=El instalador no pudo quitar todos los controladores de las versiones antiguas de WPods (error %1). Vuelve a ejecutar el instalador para reintentarlo. Los detalles están en el registro de instalación:%n%2
it.DriversFailed=Il programma di installazione non ha potuto rimuovere tutti i driver delle versioni precedenti di WPods (errore %1). Esegui di nuovo il programma di installazione per riprovare. I dettagli sono nel registro di installazione:%n%2
en.SettingUpAdapter=Setting up the Bluetooth adapter...
zhcn.SettingUpAdapter=正在设置蓝牙适配器……
zhtw.SettingUpAdapter=正在設定藍牙介面卡……
ja.SettingUpAdapter=Bluetooth アダプターを設定しています...
ko.SettingUpAdapter=Bluetooth 어댑터 설정 중...
de.SettingUpAdapter=Bluetooth-Adapter wird eingerichtet ...
fr.SettingUpAdapter=Configuration de l’adaptateur Bluetooth...
es.SettingUpAdapter=Configurando el adaptador Bluetooth...
it.SettingUpAdapter=Configurazione dell'adattatore Bluetooth...
en.ServiceStartFailed=super-airpods was installed, but Setup could not start setting up its background service: %1%n%nRun Setup again to retry.
zhcn.ServiceStartFailed=super-airpods 已安装，但安装程序无法开始设置其后台服务：%1%n%n请再次运行安装程序重试。
zhtw.ServiceStartFailed=super-airpods 已安裝，但安裝程式無法開始設定其背景服務：%1%n%n請再次執行安裝程式重試。
ja.ServiceStartFailed=super-airpods はインストールされましたが、セットアップはバックグラウンドサービスの設定を開始できませんでした: %1%n%nセットアップをもう一度実行して再試行してください。
ko.ServiceStartFailed=super-airpods가 설치되었지만 설치 프로그램이 백그라운드 서비스 설정을 시작하지 못했습니다: %1%n%n설치 프로그램을 다시 실행해 재시도하세요.
de.ServiceStartFailed=super-airpods wurde installiert, aber Setup konnte die Einrichtung des Hintergrunddiensts nicht starten: %1%n%nFühren Sie Setup erneut aus, um es wieder zu versuchen.
fr.ServiceStartFailed=super-airpods a été installé, mais le programme d’installation n’a pas pu commencer à configurer son service d’arrière-plan : %1%n%nRelancez le programme d’installation pour réessayer.
es.ServiceStartFailed=super-airpods se instaló, pero el instalador no pudo empezar a configurar su servicio en segundo plano: %1%n%nVuelve a ejecutar el instalador para reintentarlo.
it.ServiceStartFailed=super-airpods è stato installato, ma il programma di installazione non ha potuto iniziare a configurare il servizio in background: %1%n%nEsegui di nuovo il programma di installazione per riprovare.
en.ServiceFailed=super-airpods was installed, but its background service could not be set up (error %1). super-airpods cannot connect to your AirPods until it is.%n%nRun Setup again to retry. Details are in the setup log:%n%2
zhcn.ServiceFailed=super-airpods 已安装，但其后台服务设置失败（错误 %1）。设置完成前，super-airpods 无法连接 AirPods。%n%n请再次运行安装程序重试。详情见安装日志：%n%2
zhtw.ServiceFailed=super-airpods 已安裝，但其背景服務設定失敗（錯誤 %1）。設定完成前，super-airpods 無法連線 AirPods。%n%n請再次執行安裝程式重試。詳情見安裝記錄：%n%2
ja.ServiceFailed=super-airpods はインストールされましたが、バックグラウンドサービスを設定できませんでした（エラー %1）。設定が完了するまで super-airpods は AirPods に接続できません。%n%nセットアップをもう一度実行して再試行してください。詳細はセットアップログにあります:%n%2
ko.ServiceFailed=super-airpods가 설치되었지만 백그라운드 서비스를 설정하지 못했습니다(오류 %1). 설정이 완료될 때까지 super-airpods는 AirPods에 연결할 수 없습니다.%n%n설치 프로그램을 다시 실행해 재시도하세요. 자세한 내용은 설치 로그에 있습니다:%n%2
de.ServiceFailed=super-airpods wurde installiert, aber der Hintergrunddienst konnte nicht eingerichtet werden (Fehler %1). Bis dahin kann super-airpods keine Verbindung zu Ihren AirPods herstellen.%n%nFühren Sie Setup erneut aus. Details stehen im Setup-Protokoll:%n%2
fr.ServiceFailed=super-airpods a été installé, mais son service d’arrière-plan n’a pas pu être configuré (erreur %1). super-airpods ne peut pas se connecter à vos AirPods tant qu’il ne l’est pas.%n%nRelancez le programme d’installation pour réessayer. Les détails sont dans le journal d’installation :%n%2
es.ServiceFailed=super-airpods se instaló, pero su servicio en segundo plano no se pudo configurar (error %1). super-airpods no puede conectarse a tus AirPods hasta que lo esté.%n%nVuelve a ejecutar el instalador para reintentarlo. Los detalles están en el registro de instalación:%n%2
it.ServiceFailed=super-airpods è stato installato, ma il servizio in background non è stato configurato (errore %1). super-airpods non può connettersi agli AirPods finché non lo è.%n%nEsegui di nuovo il programma di installazione per riprovare. I dettagli sono nel registro di installazione:%n%2
en.TurningTestModeOff=Turning Windows Test Mode off...
zhcn.TurningTestModeOff=正在关闭 Windows 测试模式……
zhtw.TurningTestModeOff=正在關閉 Windows 測試模式……
ja.TurningTestModeOff=Windows テストモードをオフにしています...
ko.TurningTestModeOff=Windows 테스트 모드 끄는 중...
de.TurningTestModeOff=Windows-Testmodus wird ausgeschaltet ...
fr.TurningTestModeOff=Désactivation du mode Test Windows...
es.TurningTestModeOff=Desactivando el modo de prueba de Windows...
it.TurningTestModeOff=Disattivazione della modalità Test Windows...
en.UninstallMissingFile=Uninstall could not give your Bluetooth adapter back to Windows: a super-airpods file is missing. It kept usbip-win2. Install super-airpods again, then uninstall it.
zhcn.UninstallMissingFile=卸载程序无法将蓝牙适配器交还给 Windows：缺少 super-airpods 文件。已保留 usbip-win2。请重新安装 super-airpods，然后再卸载。
zhtw.UninstallMissingFile=解除安裝程式無法將藍牙介面卡交還給 Windows：缺少 super-airpods 檔案。已保留 usbip-win2。請重新安裝 super-airpods，然後再解除安裝。
ja.UninstallMissingFile=アンインストールは Bluetooth アダプターを Windows に返せませんでした: super-airpods のファイルがありません。usbip-win2 は残しました。super-airpods を再インストールしてからアンインストールしてください。
ko.UninstallMissingFile=제거 프로그램이 Bluetooth 어댑터를 Windows에 돌려주지 못했습니다: super-airpods 파일이 없습니다. usbip-win2는 유지했습니다. super-airpods를 다시 설치한 후 제거하세요.
de.UninstallMissingFile=Die Deinstallation konnte Ihren Bluetooth-Adapter nicht an Windows zurückgeben: Eine super-airpods-Datei fehlt. usbip-win2 wurde behalten. Installieren Sie super-airpods erneut und deinstallieren Sie es dann.
fr.UninstallMissingFile=La désinstallation n’a pas pu rendre votre adaptateur Bluetooth à Windows : un fichier super-airpods est manquant. usbip-win2 a été conservé. Réinstallez super-airpods, puis désinstallez-le.
es.UninstallMissingFile=La desinstalación no pudo devolver tu adaptador Bluetooth a Windows: falta un archivo de super-airpods. Conservó usbip-win2. Vuelve a instalar super-airpods y después desinstálalo.
it.UninstallMissingFile=La disinstallazione non ha potuto restituire l'adattatore Bluetooth a Windows: manca un file di super-airpods. Ha mantenuto usbip-win2. Reinstalla super-airpods, poi disinstallalo.
en.UninstallServiceRemoved=Uninstall could not remove the super-airpods background service (error %1), but it gave your Bluetooth adapter back to Windows.
zhcn.UninstallServiceRemoved=卸载程序无法移除 super-airpods 后台服务（错误 %1），但已将蓝牙适配器交还给 Windows。
zhtw.UninstallServiceRemoved=解除安裝程式無法移除 super-airpods 背景服務（錯誤 %1），但已將藍牙介面卡交還給 Windows。
ja.UninstallServiceRemoved=アンインストールは super-airpods のバックグラウンドサービスを削除できませんでしたが（エラー %1）、Bluetooth アダプターを Windows に返しました。
ko.UninstallServiceRemoved=제거 프로그램이 super-airpods 백그라운드 서비스를 제거하지 못했지만(오류 %1) Bluetooth 어댑터를 Windows에 돌려주었습니다.
de.UninstallServiceRemoved=Die Deinstallation konnte den super-airpods-Hintergrunddienst nicht entfernen (Fehler %1), hat Ihren Bluetooth-Adapter aber an Windows zurückgegeben.
fr.UninstallServiceRemoved=La désinstallation n’a pas pu supprimer le service d’arrière-plan super-airpods (erreur %1), mais elle a rendu votre adaptateur Bluetooth à Windows.
es.UninstallServiceRemoved=La desinstalación no pudo quitar el servicio en segundo plano de super-airpods (error %1), pero devolvió tu adaptador Bluetooth a Windows.
it.UninstallServiceRemoved=La disinstallazione non ha potuto rimuovere il servizio in background di super-airpods (errore %1), ma ha restituito l'adattatore Bluetooth a Windows.
en.UninstallRestoreFailed=Uninstall could not give your Bluetooth adapter back to Windows (error %1), so it kept usbip-win2. If Bluetooth does not work after you restart Windows, install super-airpods again.
zhcn.UninstallRestoreFailed=卸载程序无法将蓝牙适配器交还给 Windows（错误 %1），因此保留了 usbip-win2。如果重启 Windows 后蓝牙仍不工作，请重新安装 super-airpods。
zhtw.UninstallRestoreFailed=解除安裝程式無法將藍牙介面卡交還給 Windows（錯誤 %1），因此保留了 usbip-win2。如果重新啟動 Windows 後藍牙仍無法運作，請重新安裝 super-airpods。
ja.UninstallRestoreFailed=アンインストールは Bluetooth アダプターを Windows に返せなかったため（エラー %1）、usbip-win2 を残しました。Windows 再起動後も Bluetooth が動作しない場合は、super-airpods を再インストールしてください。
ko.UninstallRestoreFailed=제거 프로그램이 Bluetooth 어댑터를 Windows에 돌려주지 못해(오류 %1) usbip-win2를 유지했습니다. Windows를 다시 시작한 후에도 Bluetooth가 작동하지 않으면 super-airpods를 다시 설치하세요.
de.UninstallRestoreFailed=Die Deinstallation konnte Ihren Bluetooth-Adapter nicht an Windows zurückgeben (Fehler %1) und hat usbip-win2 behalten. Wenn Bluetooth nach einem Neustart von Windows nicht funktioniert, installieren Sie super-airpods erneut.
fr.UninstallRestoreFailed=La désinstallation n’a pas pu rendre votre adaptateur Bluetooth à Windows (erreur %1) et a donc conservé usbip-win2. Si Bluetooth ne fonctionne pas après le redémarrage de Windows, réinstallez super-airpods.
es.UninstallRestoreFailed=La desinstalación no pudo devolver tu adaptador Bluetooth a Windows (error %1), así que conservó usbip-win2. Si Bluetooth no funciona después de reiniciar Windows, vuelve a instalar super-airpods.
it.UninstallRestoreFailed=La disinstallazione non ha potuto restituire l'adattatore Bluetooth a Windows (errore %1), quindi ha mantenuto usbip-win2. Se Bluetooth non funziona dopo il riavvio di Windows, reinstalla super-airpods.
en.UninstallUsbipFailed=Uninstall could not remove usbip-win2 (error %1). You can remove it yourself in Windows Settings, Apps.
zhcn.UninstallUsbipFailed=卸载程序无法移除 usbip-win2（错误 %1）。你可以在 Windows 设置的“应用”中自行移除。
zhtw.UninstallUsbipFailed=解除安裝程式無法移除 usbip-win2（錯誤 %1）。你可以在 Windows 設定的「應用程式」中自行移除。
ja.UninstallUsbipFailed=アンインストールは usbip-win2 を削除できませんでした（エラー %1）。Windows 設定のアプリから自分で削除できます。
ko.UninstallUsbipFailed=제거 프로그램이 usbip-win2를 제거하지 못했습니다(오류 %1). Windows 설정의 앱에서 직접 제거할 수 있습니다.
de.UninstallUsbipFailed=Die Deinstallation konnte usbip-win2 nicht entfernen (Fehler %1). Sie können es selbst unter Windows-Einstellungen, Apps entfernen.
fr.UninstallUsbipFailed=La désinstallation n’a pas pu supprimer usbip-win2 (erreur %1). Vous pouvez le supprimer vous-même dans Paramètres Windows, Applications.
es.UninstallUsbipFailed=La desinstalación no pudo quitar usbip-win2 (error %1). Puedes quitarlo tú mismo en Configuración de Windows, Aplicaciones.
it.UninstallUsbipFailed=La disinstallazione non ha potuto rimuovere usbip-win2 (errore %1). Puoi rimuoverlo manualmente in Impostazioni Windows, App.
en.BackupFailed=Could not open heart rate backup. Continue uninstalling without exporting?
zhcn.BackupFailed=无法打开心率备份。是否不导出并继续卸载？
zhtw.BackupFailed=無法開啟心率備份。是否不匯出並繼續解除安裝？
ja.BackupFailed=心拍数バックアップを開けませんでした。エクスポートせずにアンインストールを続行しますか?
ko.BackupFailed=심박수 백업을 열 수 없습니다. 내보내지 않고 제거를 계속할까요?
de.BackupFailed=Die Herzfrequenz-Sicherung konnte nicht geöffnet werden. Ohne Export deinstallieren?
fr.BackupFailed=Impossible d’ouvrir la sauvegarde de fréquence cardiaque. Continuer la désinstallation sans exporter ?
es.BackupFailed=No se pudo abrir la copia de seguridad de frecuencia cardíaca. ¿Continuar la desinstalación sin exportar?
it.BackupFailed=Impossibile aprire il backup della frequenza cardiaca. Continuare la disinstallazione senza esportare?
en.RemoveSettings=Also remove your super-airpods settings and local heart rate history?
zhcn.RemoveSettings=是否同时删除 super-airpods 设置和本地心率记录？
zhtw.RemoveSettings=是否同時刪除 super-airpods 設定和本機心率記錄？
ja.RemoveSettings=super-airpods の設定とローカルの心拍数履歴も削除しますか?
ko.RemoveSettings=super-airpods 설정과 로컬 심박수 기록도 삭제할까요?
de.RemoveSettings=Auch Ihre super-airpods-Einstellungen und den lokalen Herzfrequenzverlauf entfernen?
fr.RemoveSettings=Supprimer aussi vos paramètres super-airpods et l’historique local de fréquence cardiaque ?
es.RemoveSettings=¿Eliminar también tu configuración de super-airpods y el historial local de frecuencia cardíaca?
it.RemoveSettings=Rimuovere anche le impostazioni di super-airpods e la cronologia locale della frequenza cardiaca?
en.UninstallTestMode=Turn Windows Test Mode off as well? This takes effect after you restart Windows.
zhcn.UninstallTestMode=是否也关闭 Windows 测试模式？重启 Windows 后生效。
zhtw.UninstallTestMode=是否也關閉 Windows 測試模式？重新啟動 Windows 後生效。
ja.UninstallTestMode=Windows テストモードもオフにしますか? Windows の再起動後に有効になります。
ko.UninstallTestMode=Windows 테스트 모드도 끌까요? Windows를 다시 시작하면 적용됩니다.
de.UninstallTestMode=Den Windows-Testmodus ebenfalls ausschalten? Dies wird nach einem Neustart von Windows wirksam.
fr.UninstallTestMode=Désactiver aussi le mode Test Windows ? Cela prend effet après le redémarrage de Windows.
es.UninstallTestMode=¿Desactivar también el modo de prueba de Windows? Surtirá efecto después de reiniciar Windows.
it.UninstallTestMode=Disattivare anche la modalità Test Windows? Avrà effetto dopo il riavvio di Windows.

[Tasks]
Name: desktopicon; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: startup; Description: "{cm:Startup}"; Check: IsFirstInstall

[InstallDelete]
; Service files the previous update moved aside while the service used them (see MoveServiceFilesAside).
Type: files; Name: "{app}\*.old-*"
; Left by an older service version that rotated its log; nothing writes it any more.
Type: files; Name: "{commonappdata}\WPods\logs\service.1.log"
; Folders fully owned by the app: drop files a previous version had (e.g. a removed locale would stay selectable).
Type: filesandordirs; Name: "{app}\locales"
Type: filesandordirs; Name: "{app}\licenses"
; The C# version's own files: its app and .NET service (stopped first, see HandOverLegacyService), the .NET and
; WebView2 libraries they shipped, its C++ helper, its web interface and its shortcuts. The other native DLLs and the
; models are replaced.
Type: files; Name: "{app}\WPods.exe"
Type: files; Name: "{app}\WPods.dll"
Type: files; Name: "{app}\WPods.deps.json"
Type: files; Name: "{app}\WPods.runtimeconfig.json"
Type: files; Name: "{app}\WPods.Service.exe"
Type: files; Name: "{app}\WPods.Service.dll"
Type: files; Name: "{app}\WPods.Service.deps.json"
Type: files; Name: "{app}\WPods.Service.runtimeconfig.json"
Type: files; Name: "{app}\Microsoft.Web.WebView2.Core.dll"
Type: files; Name: "{app}\Microsoft.Web.WebView2.WinForms.dll"
Type: files; Name: "{app}\WebView2Loader.dll"
Type: files; Name: "{app}\System.ServiceProcess.ServiceController.dll"
Type: files; Name: "{app}\System.Diagnostics.EventLog.dll"
Type: files; Name: "{app}\System.Diagnostics.EventLog.Messages.dll"
Type: files; Name: "{app}\dotnet-THIRD-PARTY-NOTICES.txt"
Type: files; Name: "{app}\wpods_native.dll"
Type: filesandordirs; Name: "{app}\web"
Type: files; Name: "{autoprograms}\WPods.lnk"
Type: files; Name: "{autodesktop}\WPods.lnk"

[Files]
Source: "..\.build\publish\*"; DestDir: "{app}"; Excludes: "*.pdb"; Flags: ignoreversion recursesubdirs createallsubdirs
; Removes the drivers of WPods 0.2.x and older (updates and uninstall).
Source: "drivers.ps1"; DestDir: "{app}\drivers"; Flags: ignoreversion
; Extracted to {tmp} and run by PrepareToInstall, before any file is copied.
Source: "..\.build\deps\{#UsbipSetup}"; Flags: dontcopy
; One-time update steps, extracted to {tmp} (see RunUpdateSteps).
Source: "low-latency.ps1"; Flags: dontcopy
Source: "stereo-mic.ps1"; Flags: dontcopy

[UninstallDelete]
Type: files; Name: "{app}\drivers\installed.txt"
; Updates the service downloaded.
Type: filesandordirs; Name: "{commonappdata}\WPods\updates"

[Icons]
Name: "{autoprograms}\super-airpods"; Comment: "super-airpods {#DisplayVersion}"; Filename: "{app}\wair-pods.exe"
Name: "{autodesktop}\super-airpods"; Comment: "super-airpods {#DisplayVersion}"; Filename: "{app}\wair-pods.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\wair-pods.exe"; Parameters: "--setup-language --lang {cm:Locale}"; Check: IsFirstInstall; Flags: runasoriginaluser waituntilterminated skipifsilent
; The app writes the HKCU Run value itself, as the user who started Setup (never the elevating admin).
Filename: "{app}\wair-pods.exe"; Parameters: "--register-startup"; Tasks: startup; Check: IsFirstInstall; Flags: runasoriginaluser waituntilterminated
; An update from the C# version moves "start with Windows" from its WPods Run value to the app's own.
Filename: "{sys}\WindowsPowerShell\v1.0\powershell.exe"; Parameters: "{code:MoveStartupParams}"; Check: MovesStartup; Flags: runasoriginaluser runhidden waituntilterminated
Filename: "{app}\wair-pods.exe"; Description: "{cm:LaunchProgram,super-airpods}"; Check: not FromService; Flags: postinstall runasoriginaluser nowait

[UninstallRun]
; Runs before the service and usbip-win2 are removed (usPostUninstall); the RunOnceId matches the
; entry of WPods 0.2.x, so it runs once.
Filename: "{sys}\WindowsPowerShell\v1.0\powershell.exe"; Parameters: "-NoProfile -NonInteractive -ExecutionPolicy Bypass -File ""{app}\drivers\drivers.ps1"" -Uninstall"; Flags: runhidden waituntilterminated logoutput; RunOnceId: "Drivers"

[Code]
const
  RunKey = 'Software\Microsoft\Windows\CurrentVersion\Run';
  UsbipSetup = '{#UsbipSetup}';
  ServiceName = 'WPodsService';
  ServiceExe = 'wair-service.exe';
  // The C# version's service program (WPods 0.4.x and older).
  LegacyServiceExe = 'WPods.Service.exe';
  // HKLM 64-bit view: TestSigningByWPods (WPods 0.2.x turned Test Mode on), UsbipInstalledByWPods.
  WPodsKey = 'SOFTWARE\WPods';
  SystemCodeIntegrityInformation = 103;
  CodeIntegrityOptionTestSign = 2;
  BitLockerOff = 0;
  BitLockerSuspended = 10;
  BitLockerOn = 11;
  BitLockerConverting = 12;
  // Exit code of the TestSigningConfigured script when {current} has testsigning set.
  BcdTestSigningSet = 10;

type
  TCodeIntegrityInformation = record
    Length: Cardinal;
    Options: Cardinal;
  end;

var
  ProgressPage: TOutputProgressWizardPage;
  BluetoothPage: TOutputMsgWizardPage;
  AdapterChecked: Boolean;
  // "Leave Test Mode" page and its controls; nil when the page is not needed (see NeedsLeavePage).
  LeavePage: TWizardPage;
  LeaveTestModeBox: TNewCheckBox;
  FirmwareButton: TNewButton;
  RecoveryKeyBox: TNewCheckBox;
  // BitLocker('status') result, read once for the Leave Test Mode page.
  BitLockerStatus: Integer;
  // {current} has testsigning set (it may only apply after the next restart).
  TestModeConfigured: Boolean;
  // This run turned test signing off (so it is not done twice).
  TestModeTurnedOff: Boolean;
  // Setup closes itself for the firmware restart: no "Exit Setup?" question.
  ClosingForFirmware: Boolean;
  RemoveSettings: Boolean;
  FirstInstall: Boolean;
  // The version this run updates, '' on a first install.
  PreviousVersion: String;
  // Uninstall: the Bluetooth adapter is back on Windows' own driver, so usbip-win2 may go.
  AdapterRestored: Boolean;
  // Uninstall: usbip-win2 was installed by Setup but stays, so its marker must stay too.
  UsbipKept: Boolean;
  // Uninstall: this run removed usbip-win2 (and with it the virtual adapter's device nodes).
  UsbipRemoved: Boolean;
  // Uninstall: the service files were kept aside, so the service is removed at the end (usPostUninstall).
  ServiceKeptForLater: Boolean;
  // BitLocker on the OS drive was suspended by this run (so only this run may resume it).
  BitLockerSuspendedByRun: Boolean;
  // This run installed usbip-win2, which works only after a restart.
  UsbipJustInstalled: Boolean;
  // A failed child installer may have left usbip.exe behind. Re-check on Retry.
  UsbipFailed: Boolean;
  // The stamp of the service files MoveServiceFilesAside renamed ('' = none moved, or moved back).
  MovedAsideStamp: String;
  // The files are installed (ssPostInstall reached): no rollback can take the new service files away any more.
  FilesInstalled: Boolean;
  // This run updates the C# version (its WPods.exe or WPods.Service.exe was in {app} when the install started).
  LegacyInstall: Boolean;
  // HandOverLegacyService stopped the C# service with the adapter kept on WinUSB; a copy of it is in {tmp}\legacy.
  LegacyStopped: Boolean;

function InitializeSetup: Boolean;
begin
  // Read once, before this install registers itself: an update must not touch the user's startup choice.
  FirstInstall := not RegKeyExists(HKLM64,
    'Software\Microsoft\Windows\CurrentVersion\Uninstall\{08E1B0A8-4D58-46F6-B9EC-006F5CC3A69F}_is1');
  if not RegQueryStringValue(HKLM64,
    'Software\Microsoft\Windows\CurrentVersion\Uninstall\{08E1B0A8-4D58-46F6-B9EC-006F5CC3A69F}_is1',
    'DisplayVersion', PreviousVersion) then
    PreviousVersion := '';
  Result := True;
end;

// Startup is owned by the app; Setup offers it only on a first install.
function IsFirstInstall: Boolean;
begin
  Result := FirstInstall;
end;

// Started silently as SYSTEM by the wair-pods service to install an update; the service reopens the app.
function FromService: Boolean;
begin
  Result := ExpandConstant('{param:FROMSERVICE|0}') = '1';
end;

function NtQuerySystemInformation(InfoClass: Integer; var Info: TCodeIntegrityInformation; InfoLength: Cardinal;
  var ReturnLength: Cardinal): Integer;
  external 'NtQuerySystemInformation@ntdll.dll stdcall';

function PowerShell: String;
begin
  Result := ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe');
end;

// PowerShell single-quoted string literal.
function PSString(const S: String): String;
begin
  Result := S;
  StringChangeEx(Result, '''', '''''', True);
  Result := '''' + Result + '''';
end;

function L(const Key: String): String;
begin
  Result := CustomMessage(Key);
end;

function LF(const Key: String; const Args: array of String): String;
begin
  Result := FmtMessage(L(Key), Args);
end;

function Who: String;
begin
  if IsUninstaller then
    Result := L('UninstallActor')
  else
    Result := L('SetupActor');
end;

function WPodsFlag(const Name: String): Boolean;
var
  Value: Cardinal;
begin
  Result := RegQueryDWordValue(HKLM64, WPodsKey, Name, Value) and (Value = 1);
end;

// WPods 0.2.x turned Windows test signing on (it wrote this marker).
function TestSigningByWPods: Boolean;
begin
  Result := WPodsFlag('TestSigningByWPods');
end;

procedure DeleteTestSigningMarker;
begin
  RegDeleteValue(HKLM64, WPodsKey, 'TestSigningByWPods');
  RegDeleteKeyIfEmpty(HKLM64, WPodsKey);
end;

// Running state, not the boot configuration: a TESTSIGNING change only applies after a restart.
function TestSigningOn: Boolean;
var
  Info: TCodeIntegrityInformation;
  ReturnLength: Cardinal;
begin
  Info.Length := 8;
  Info.Options := 0;
  Result := (NtQuerySystemInformation(SystemCodeIntegrityInformation, Info, 8, ReturnLength) = 0) and
    ((Info.Options and CodeIntegrityOptionTestSign) <> 0);
end;

// HKLM 64-bit view; a missing value or 0 means off or a legacy BIOS.
function SecureBootOn: Boolean;
var
  Value: Cardinal;
begin
  Result := RegQueryDWordValue(HKLM64, 'SYSTEM\CurrentControlSet\Control\SecureBoot\State',
    'UEFISecureBootEnabled', Value) and (Value = 1);
end;

// BitLocker 'status', 'suspend' (for RebootCount restarts) or 'resume' on the OS drive via WMI, as the BitLocker
// module is missing on some Home installs. Any result but a BitLocker* code is a failure, which callers treat as
// "may be protected": a boot configuration change under BitLocker makes Windows ask for the recovery key.
function BitLocker(const Action: String; const RebootCount: Integer): Integer;
var
  Code: Integer;
begin
  if not Exec(PowerShell, '-NoProfile -NonInteractive -ExecutionPolicy Bypass -Command "' +
    '$ErrorActionPreference = ''Stop''; try { ' +
    '$v = Get-CimInstance -Namespace root/CIMV2/Security/MicrosoftVolumeEncryption -ClassName Win32_EncryptableVolume | ' +
    'Where-Object DriveLetter -eq $env:SystemDrive; $a = ' + PSString(Action) + '; ' +
    'if (-not $v) { if ($a -eq ''resume'') { exit 0 }; exit 1 }; ' +
    'if ($a -eq ''resume'') { ' +
    'if ((Invoke-CimMethod -InputObject $v -MethodName EnableKeyProtectors).ReturnValue -eq 0) { exit 0 }; exit 1 }; ' +
    '$p = (Invoke-CimMethod -InputObject $v -MethodName GetProtectionStatus).ProtectionStatus; ' +
    'if ($p -eq 0) { $c = (Invoke-CimMethod -InputObject $v -MethodName GetConversionStatus).ConversionStatus; ' +
    'if ($c -eq 0 -or $c -eq 1) { exit ' + IntToStr(BitLockerOff) + ' }; ' +
    'if ($c -ge 2 -and $c -le 5) { exit ' + IntToStr(BitLockerConverting) + ' }; exit 1 }; ' +
    'if ($p -ne 1) { exit 1 }; ' +
    'if ($a -eq ''status'') { exit ' + IntToStr(BitLockerOn) + ' }; ' +
    'if ((Invoke-CimMethod -InputObject $v -MethodName DisableKeyProtectors ' +
    '-Arguments @{DisableCount = [uint32]' + IntToStr(RebootCount) + '}).ReturnValue -ne 0) { exit 1 }; ' +
    'if ((Invoke-CimMethod -InputObject $v -MethodName GetProtectionStatus).ProtectionStatus -ne 0) { exit 1 }; ' +
    'exit ' + IntToStr(BitLockerSuspended) + ' } catch { exit 1 }"', '', SW_HIDE, ewWaitUntilTerminated, Code) then begin
    Log('Could not run PowerShell for BitLocker ' + Action + ': ' + SysErrorMessage(Code));
    Code := -1;
  end;
  Result := Code;
end;

// Only BitLockerOff (off or already suspended) and BitLockerSuspended allow a boot change, see BitLockerSafe.
function SuspendBitLocker(const RebootCount: Integer): Integer;
begin
  Result := BitLocker('suspend', RebootCount);
  if Result = BitLockerSuspended then begin
    BitLockerSuspendedByRun := True;
    Log(Format('BitLocker suspended on the OS drive for the next %d restart(s).', [RebootCount]));
  end else if Result = BitLockerOff then
    Log('BitLocker does not protect the OS drive (off or already suspended).')
  else if Result = BitLockerConverting then
    Log('BitLocker is still encrypting or decrypting the OS drive; nothing was changed.')
  else
    Log(Format('Could not confirm that BitLocker is off or suspended on the OS drive (exit code %d).', [Result]));
end;

// True when a SuspendBitLocker result allows changing the boot configuration.
function BitLockerSafe(const Code: Integer): Boolean;
begin
  Result := (Code = BitLockerOff) or (Code = BitLockerSuspended);
end;

// Resumes BitLocker only when this run suspended it; false when it stays suspended.
function ResumeBitLocker: Boolean;
begin
  Result := True;
  if not BitLockerSuspendedByRun then
    Exit;
  Result := BitLocker('resume', 0) = BitLockerOff;
  if Result then begin
    BitLockerSuspendedByRun := False;
    Log('BitLocker resumed on the OS drive.');
  end else
    Log('Could not resume BitLocker on the OS drive; it stays suspended for the restarts it was suspended for.');
end;

// How to suspend BitLocker for RebootCount restarts by hand, for every case Setup cannot do it safely itself.
function BitLockerManualSteps(const RebootCount: Integer): String;
begin
  Result := LF('BitLockerManual', [ExpandConstant('{sd}'), IntToStr(RebootCount)]);
end;

// Boot configuration, not the running state: {current} has testsigning set. A failed read counts as not set.
function TestSigningConfigured: Boolean;
var
  Code: Integer;
begin
  Result := Exec(PowerShell, '-NoProfile -NonInteractive -ExecutionPolicy Bypass -Command "' +
    '$ErrorActionPreference = ''Stop''; try { ' +
    '$o = [wmi]''root\wmi:BcdObject.Id=\"{fa926493-6f1c-4193-a414-58f0b2456d1e}\",StoreFilePath=\"\"''; ' +
    '$e = $o.GetElement(0x16000049); ' +
    'if ($e.ReturnValue -and $e.Element.Boolean) { exit ' + IntToStr(BcdTestSigningSet) + ' }; exit 0 ' +
    '} catch { exit 0 }"', '', SW_HIDE, ewWaitUntilTerminated, Code) and (Code = BcdTestSigningSet);
end;

// Turns test signing off only when BitLocker is confirmed off or suspended, else Windows asks for the recovery key.
// The suspend covers 2 restarts: this change and turning Secure Boot back on.
function TurnTestSigningOff(const ShowDone: Boolean): Boolean;
var
  Code: Integer;
  Manual, Msg: String;
begin
  Result := False;
  Manual := L('TestModeManual') + #13#10#13#10 + BitLockerManualSteps(2) + #13#10#13#10 +
    L('TestModeCommand');
  Code := SuspendBitLocker(2);
  if Code = BitLockerConverting then begin
    SuppressibleMsgBox(LF('TestModeConverting', [ExpandConstant('{sd}'), Manual]), mbError, MB_OK, IDOK);
    Exit;
  end;
  if not BitLockerSafe(Code) then begin
    SuppressibleMsgBox(LF('TestModeUnsafe', [Who, ExpandConstant('{sd}'), Manual]), mbError, MB_OK, IDOK);
    Exit;
  end;
  if not Exec(ExpandConstant('{sys}\bcdedit.exe'), '/set testsigning off', '', SW_HIDE, ewWaitUntilTerminated,
    Code) then
    Log('Could not run bcdedit to turn Windows test signing off: ' + SysErrorMessage(Code))
  else if Code <> 0 then
    Log(Format('Could not turn Windows test signing off (bcdedit exit code %d).', [Code]))
  else begin
    Result := True;
    Log('Windows test signing turned off; it takes effect after a restart.');
    if ShowDone then begin
      Msg := L('TestModeDone');
      if BitLockerSuspendedByRun then
        Msg := Msg + ' ' + L('TestModeSuspended');
      SuppressibleMsgBox(Msg + #13#10#13#10 + L('TestModeLater') + #13#10#13#10 +
        BitLockerManualSteps(1), mbInformation, MB_OK, IDOK);
    end;
    Exit;
  end;
  // bcdedit failed, so the boot configuration is unchanged: undo this run's suspend.
  ResumeBitLocker;
  SuppressibleMsgBox(LF('TestModeFailed', [Who, Manual]), mbError, MB_OK, IDOK);
end;

// TurnTestSigningOff, then the marker goes (it only stays while Test Mode may still be on).
function LeaveTestMode(const ShowDone: Boolean): Boolean;
begin
  Result := TurnTestSigningOff(ShowDone);
  if Result then begin
    TestModeTurnedOff := True;
    DeleteTestSigningMarker;
  end;
end;

function UsbipInstalled: Boolean;
begin
  Result := FileExists(ExpandConstant('{commonpf64}\USBip\usbip.exe'));
end;

// usbip-win2 installed by an earlier run still waits for a restart (the service clears the value when it starts).
function ServiceWaitsForRestart: Boolean;
var
  Value: Cardinal;
begin
  Result := RegQueryDWordValue(HKLM64, 'SOFTWARE\WPods\Service', 'WaitsForRestart', Value) and (Value = 1);
  // Windows removes this volatile subkey on reboot even if the service fails to start.
  if Result and RegQueryDWordValue(HKLM64, 'SOFTWARE\WPods\Service', 'RestartScoped', Value) and (Value = 1) then
    Result := RegKeyExists(HKLM64, 'SOFTWARE\WPods\Service\RestartThisBoot');
end;

function ServiceRegistered: Boolean;
begin
  Result := RegKeyExists(HKLM64, 'SYSTEM\CurrentControlSet\Services\' + ServiceName);
end;

function UsbipError(Code: Integer; Started: Boolean): String;
begin
  if not Started then
    Result := LF('UsbipStart', [SysErrorMessage(Code)])
  else if Code = 7 then
    Result := L('UsbipBlocked')
  else if Code = 8 then
    Result := L('UsbipRestart')
  else if Code = 0 then
    Result := L('UsbipMissing')
  else
    Result := LF('UsbipFailed', [IntToStr(Code)]);
  Result := Result + #13#10 + LF('SetupLog', [ExpandConstant('{log}')]);
end;

// Installs the bundled usbip-win2 and records it for Uninstall. Returns '' on success, else the error to show.
function InstallUsbip: String;
var
  Code, I: Integer;
  LogFile: String;
  Lines: TArrayOfString;
begin
  Result := '';
  ProgressPage.SetText(L('PreparingBluetooth'), '');
  ProgressPage.Show;
  try
    ExtractTemporaryFile(UsbipSetup);
    LogFile := ExpandConstant('{tmp}\usbip-setup.log');
    // No desktop shortcut: usbip-win2 is a part of wair-pods, not an app the user opens.
    if not Exec(ExpandConstant('{tmp}\' + UsbipSetup), '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /MERGETASKS="!desktopicon" ' +
      '/LOG="' + LogFile + '"', '', SW_HIDE, ewWaitUntilTerminated, Code) then
      Result := UsbipError(Code, False)
    else begin
      Log(Format('usbip-win2 installer exit code: %d', [Code]));
      if (Code = 0) and UsbipInstalled then begin
        UsbipJustInstalled := True;
        if not RegWriteDWordValue(HKLM64, WPodsKey, 'UsbipInstalledByWPods', 1) then
          Log('Could not record HKLM64\SOFTWARE\WPods\UsbipInstalledByWPods.');
      end else begin
        // Its log lives in {tmp}, which goes when Setup exits: keep it in this log.
        if LoadStringsFromFile(LogFile, Lines) then
          for I := 0 to GetArrayLength(Lines) - 1 do
            Log('usbip-win2: ' + Lines[I]);
        Result := UsbipError(Code, True);
      end;
    end;
  finally
    ProgressPage.Hide;
  end;
end;

// Runs a service program with Params; True when it exits with 0.
function RunService(const Exe, Params: String): Boolean;
var
  Code: Integer;
begin
  Result := False;
  if not ExecAndLogOutput(Exe, Params, '', SW_HIDE, ewWaitUntilTerminated, Code, nil) then
    Log('Could not run ' + Exe + ' ' + Params + ': ' + SysErrorMessage(Code))
  else if Code <> 0 then
    Log(Format('%s %s exit code: %d', [Exe, Params, Code]))
  else
    Result := True;
end;

// Stops the old service with the adapter kept on WinUSB, so InstallService starts the new one without a driver switch.
procedure StopService;
var
  Exe: String;
begin
  Exe := ExpandConstant('{app}\' + ServiceExe);
  if FileExists(Exe) then
    RunService(Exe, '--stop');
end;

// Files the running service keeps open. Files in use can be renamed, so they are moved aside before the copy or
// delete and the service (and Bluetooth) keeps running until the end; if a rename fails, it is stopped first.
// wair-service.exe loads no DLL of its own.
function ServiceFiles: TArrayOfString;
begin
  SetArrayLength(Result, 1);
  Result[0] := ServiceExe;
end;

// Puts moved-aside files back where nothing replaced them: after a partial move or a cancelled or failed install.
procedure MoveServiceFilesBack;
var
  Names: TArrayOfString;
  I: Integer;
  Path: String;
begin
  if MovedAsideStamp = '' then
    Exit;
  Names := ServiceFiles;
  for I := 0 to GetArrayLength(Names) - 1 do begin
    Path := ExpandConstant('{app}\') + Names[I];
    if FileExists(Path + '.old-' + MovedAsideStamp) and not FileExists(Path) then
      if RenameFile(Path + '.old-' + MovedAsideStamp, Path) then
        Log('Moved ' + Path + ' back.')
      else
        Log('Could not move ' + Path + ' back.');
  end;
  MovedAsideStamp := '';
end;

// False when a file could not be moved aside; the files already moved are put back then.
function MoveServiceFilesAside: Boolean;
var
  Names: TArrayOfString;
  I: Integer;
  Path: String;
begin
  Result := True;
  Names := ServiceFiles;
  MovedAsideStamp := GetDateTimeString('yyyymmddhhnnss', #0, #0);
  for I := 0 to GetArrayLength(Names) - 1 do begin
    Path := ExpandConstant('{app}\') + Names[I];
    if FileExists(Path) and not RenameFile(Path, Path + '.old-' + MovedAsideStamp) then begin
      Log('Could not move ' + Path + ' aside.');
      MoveServiceFilesBack;
      Result := False;
      Exit;
    end;
  end;
end;

// Deletes the files moved aside, once the service that used them is gone (retries while its process exits).
procedure DeleteServiceFilesAside;
var
  F: TFindRec;
begin
  if FindFirst(ExpandConstant('{app}\*.old-*'), F) then
    try
      repeat
      begin
        DelayDeleteFile(ExpandConstant('{app}\') + F.Name, 20);
        if FileExists(ExpandConstant('{app}\') + F.Name) then
          Log('Could not delete ' + F.Name);
      end
      until not FindNext(F);
    finally
      FindClose(F);
    end;
end;

// The C# version's .NET service program and the files it runs with.
function LegacyServiceFiles: TArrayOfString;
begin
  SetArrayLength(Result, 8);
  Result[0] := LegacyServiceExe;
  Result[1] := 'WPods.Service.dll';
  Result[2] := 'WPods.Service.deps.json';
  Result[3] := 'WPods.Service.runtimeconfig.json';
  Result[4] := 'System.ServiceProcess.ServiceController.dll';
  Result[5] := 'System.Diagnostics.EventLog.dll';
  Result[6] := 'System.Diagnostics.EventLog.Messages.dll';
  // Its jitter buffer.
  Result[7] := 'wpods_native.dll';
end;

// Copies the C# service to {tmp}\legacy: [InstallDelete] removes it from {app}, and a rollback still needs it.
function CopyLegacyService: Boolean;
var
  Names: TArrayOfString;
  I: Integer;
  Dir: String;
begin
  Result := True;
  Dir := ExpandConstant('{tmp}\legacy');
  ForceDirectories(Dir);
  Names := LegacyServiceFiles;
  for I := 0 to GetArrayLength(Names) - 1 do
    if FileExists(ExpandConstant('{app}\') + Names[I]) and
      not FileCopy(ExpandConstant('{app}\') + Names[I], Dir + '\' + Names[I], False) then begin
      Log('Could not copy ' + Names[I] + ' to ' + Dir + '.');
      Result := False;
      Exit;
    end;
end;

// Removes the C# service with its copy in {tmp}\legacy, which gives the adapter back to Windows' own driver.
procedure UninstallLegacyCopy;
var
  Exe: String;
begin
  Exe := ExpandConstant('{tmp}\legacy\' + LegacyServiceExe);
  if not RunService(Exe, '--uninstall') then
    RunService(Exe, '--restore-native');
end;

// Update from the C# version, before [InstallDelete] removes its files: the old program stops its service with the
// adapter kept on WinUSB and the service's settings (HKLM\SOFTWARE\WPods\Service) kept, as on any update;
// InstallService then points the service at wair-service.exe. Without a copy for a rollback, or if it does not stop,
// the old service is uninstalled instead: the adapter goes back to Windows' own driver (its settings with it) and
// wair-service.exe takes it over as on a first install.
procedure HandOverLegacyService;
var
  Exe: String;
begin
  Exe := ExpandConstant('{app}\' + LegacyServiceExe);
  if CopyLegacyService and RunService(Exe, '--stop') then begin
    LegacyStopped := True;
    Exit;
  end;
  if not RunService(Exe, '--uninstall') then
    RunService(Exe, '--restore-native');
end;

// A rolled-back update from the C# version: its service starts again if its files are still in {app}, else it is
// removed so Bluetooth works on Windows' own driver until Setup runs again.
procedure RestoreLegacyService;
begin
  if not RunService(ExpandConstant('{app}\' + LegacyServiceExe), '--install') then
    UninstallLegacyCopy;
end;

// Logs the Bluetooth LE, input and paired classic devices to the Setup log and C:\ProgramData\WPods-bluetooth.txt,
// which is kept after uninstall.
procedure LogBluetoothDevices(const Stage: String);
var
  Code: Integer;
begin
  ExecAndLogOutput(PowerShell, '-NoProfile -NonInteractive -Command "' +
    '$o = @(''=== ' + Stage + ' '' + (Get-Date -Format ''yyyy-MM-dd HH:mm:ss'')); ' +
    '$p = @{}; foreach ($d in Get-PnpDevice -ErrorAction SilentlyContinue) { $p[$d.InstanceId] = $d }; ' +
    'foreach ($c in ''BTHLE'', ''BTHLEDevice'', ''BTHENUM'') { ' +
    'foreach ($k in Get-ChildItem (''HKLM:\SYSTEM\CurrentControlSet\Enum\'' + $c) -ErrorAction SilentlyContinue) { ' +
    'foreach ($i in Get-ChildItem $k.PSPath) { $id = $c + ''\'' + $k.PSChildName + ''\'' + $i.PSChildName; ' +
    'if ($c -eq ''BTHENUM'' -and $id -notmatch ''Dev_|00001124|00001812'') { continue }; ' +
    '$d = $p[$id]; $o += (''{0} | present={1} | {2}'' -f $id, $d.Present, $d.FriendlyName) } } }; ' +
    '$o += ''paired classic: '' + ((Get-ChildItem HKLM:\SYSTEM\CurrentControlSet\Services\BTHPORT\Parameters\Devices ' +
    '-ErrorAction SilentlyContinue).PSChildName -join '', ''); ' +
    '$o | Add-Content C:\ProgramData\WPods-bluetooth.txt; $o"', '', SW_HIDE, ewWaitUntilTerminated, Code, nil);
end;

// Pages: Leave Test Mode.

// A word-wrapped label at Top, as wide as the page, as high as its text.
function AddText(const Page: TWizardPage; const Top: Integer; const Text: String): TNewStaticText;
begin
  Result := TNewStaticText.Create(Page);
  Result.Parent := Page.Surface;
  Result.Top := Top;
  Result.Width := Page.SurfaceWidth;
  Result.AutoSize := False;
  Result.WordWrap := True;
  Result.Caption := Text;
  Result.AdjustHeight;
end;

// Next needs the recovery key box when Test Mode is to change with BitLocker maybe on; the firmware restart always
// needs it, plus the Test Mode box while testsigning is still set.
procedure UpdateLeavePage(Sender: TObject);
var
  KeyOk: Boolean;
begin
  KeyOk := True;
  if RecoveryKeyBox <> nil then
    KeyOk := RecoveryKeyBox.Checked;
  WizardForm.NextButton.Enabled := KeyOk or not LeaveTestModeBox.Checked;
  if FirmwareButton <> nil then
    FirmwareButton.Enabled := KeyOk and (LeaveTestModeBox.Checked or not TestModeConfigured);
end;

// Restarts into the UEFI firmware settings so the user can turn Secure Boot back on. Setup closes without installing.
// Test Mode is turned off first when the box is ticked; BitLocker is suspended first either way.
procedure FirmwareButtonClick(Sender: TObject);
var
  Code: Integer;
  Msg: String;
begin
  Msg := L('FirmwareConfirm');
  if LeaveTestModeBox.Checked and not TestModeTurnedOff then
    Msg := Msg + ' ' + L('FirmwareTestMode');
  if RecoveryKeyBox <> nil then
    Msg := Msg + ' ' + L('FirmwareSuspend');
  if MsgBox(Msg, mbConfirmation, MB_YESNO or MB_DEFBUTTON2) <> IDYES then
    Exit;
  if LeaveTestModeBox.Checked and not TestModeTurnedOff then begin
    // Suspends BitLocker for 2 restarts itself, and reports its own errors.
    if not LeaveTestMode(False) then
      Exit;
  end else if not BitLockerSafe(SuspendBitLocker(1)) then begin
    MsgBox(LF('FirmwareUnsafe', [ExpandConstant('{sd}'), BitLockerManualSteps(1)]), mbError, MB_OK);
    Exit;
  end;
  if not Exec(ExpandConstant('{sys}\shutdown.exe'), '/r /fw /t 0', '', SW_HIDE, ewWaitUntilTerminated, Code) or
    (Code <> 0) then begin
    Log(Format('Could not restart into the firmware settings (code %d).', [Code]));
    MsgBox(LF('FirmwareFailed', [IntToStr(Code)]), mbError, MB_OK);
    Exit;
  end;
  Log('Restarting into the firmware settings.');
  ClosingForFirmware := True;
  WizardForm.Close;
end;

// Upgrade page, shown when Windows Test Mode is on: offers to turn it off (and Secure Boot back on), with a BitLocker
// warning when BitLocker is on or Setup could not tell.
procedure CreateLeavePage(const AfterID: Integer);
var
  Text: TNewStaticText;
  Memo: TNewMemo;
  Top: Integer;
begin
  LeavePage := CreateCustomPage(AfterID, L('LeaveTitle'), L('LeaveDescription'));
  Text := AddText(LeavePage, 0, L('LeaveBody'));
  Top := Text.Top + Text.Height + ScaleY(6);
  LeaveTestModeBox := TNewCheckBox.Create(LeavePage);
  LeaveTestModeBox.Parent := LeavePage.Surface;
  LeaveTestModeBox.Top := Top;
  LeaveTestModeBox.Width := LeavePage.SurfaceWidth;
  LeaveTestModeBox.Height := ScaleY(17);
  LeaveTestModeBox.Caption := L('LeaveCheckbox');
  // Checked only when WPods turned it on: otherwise the user (or other software) did.
  LeaveTestModeBox.Checked := TestSigningByWPods;
  LeaveTestModeBox.OnClick := @UpdateLeavePage;
  Top := Top + LeaveTestModeBox.Height + ScaleY(12);

  if not SecureBootOn then begin
    Text := AddText(LeavePage, Top, L('SecureBootSteps'));
    Top := Text.Top + Text.Height + ScaleY(6);
    FirmwareButton := TNewButton.Create(LeavePage);
    FirmwareButton.Parent := LeavePage.Surface;
    FirmwareButton.Top := Top;
    FirmwareButton.Width := LeavePage.SurfaceWidth;
    FirmwareButton.Height := WizardForm.NextButton.Height;
    FirmwareButton.Caption := L('FirmwareButton');
    FirmwareButton.OnClick := @FirmwareButtonClick;
    Top := Top + FirmwareButton.Height + ScaleY(12);
  end;

  if BitLockerStatus <> BitLockerOff then begin
    RecoveryKeyBox := TNewCheckBox.Create(LeavePage);
    RecoveryKeyBox.Parent := LeavePage.Surface;
    RecoveryKeyBox.Height := ScaleY(17);
    RecoveryKeyBox.Top := LeavePage.SurfaceHeight - RecoveryKeyBox.Height;
    RecoveryKeyBox.Width := LeavePage.SurfaceWidth;
    RecoveryKeyBox.Caption := L('RecoveryCheckbox');
    RecoveryKeyBox.OnClick := @UpdateLeavePage;
    Memo := TNewMemo.Create(LeavePage);
    Memo.Parent := LeavePage.Surface;
    Memo.Top := Top;
    Memo.Width := LeavePage.SurfaceWidth;
    Memo.Height := RecoveryKeyBox.Top - ScaleY(6) - Top;
    Memo.ScrollBars := ssVertical;
    Memo.ReadOnly := True;
    Memo.WantReturns := False;
    Memo.Font.Style := [fsBold];
    if BitLockerStatus = BitLockerOn then
      Memo.Text := LF('BitLockerOn', [ExpandConstant('{sd}')])
    else
      Memo.Text := LF('BitLockerUnknown', [ExpandConstant('{sd}')]);
    Memo.Text := Memo.Text + ' ' + L('BitLockerWarning');
  end;
end;

// Needed on an update (or where WPods 0.2.x turned Test Mode on) while Test Mode is on or set. Never when silent: a
// silent run changes nothing and keeps the marker, so Uninstall or a later Setup still offers it.
function NeedsLeavePage: Boolean;
begin
  Result := False;
  if WizardSilent or (FirstInstall and not TestSigningByWPods) then
    Exit;
  TestModeConfigured := TestSigningConfigured;
  Result := TestModeConfigured or TestSigningOn;
end;

procedure InitializeWizard;
begin
  ProgressPage := CreateOutputProgressPage(SetupMessage(msgWizardPreparing), SetupMessage(msgPreparingDesc));
  BluetoothPage := CreateOutputMsgPage(wpLicense, L('BluetoothTitle'), L('BluetoothDescription'), L('BluetoothBody'));
  if NeedsLeavePage then begin
    BitLockerStatus := BitLocker('status', 0);
    CreateLeavePage(BluetoothPage.ID);
  end;
end;

// The Bluetooth adapter page explains the service, so it is shown until the service is registered.
function ShouldSkipPage(PageID: Integer): Boolean;
begin
  Result := (PageID = BluetoothPage.ID) and ServiceRegistered;
end;

// The PC's Bluetooth adapters: 0 = a USB adapter wair-pods can use (or none at all), 3 = only adapters not connected
// over USB (UART, SDIO). Same rule as the service (code B3).
function AdapterProblem: Integer;
begin
  if not Exec(PowerShell, '-NoProfile -NonInteractive -Command "' +
    '$r = @(Get-PnpDevice -PresentOnly -Class Bluetooth -ErrorAction Ignore | Where-Object { $_.InstanceId -notmatch ''^BTH'' } | ForEach-Object InstanceId); ' +
    'if (($r.Count -eq 0) -or ($r | Where-Object { $_ -match ''^USB\\VID_'' })) { exit 0 }; exit 3"', '', SW_HIDE,
    ewWaitUntilTerminated, Result) then
    Result := 0;
  Log(Format('Bluetooth adapter check: %d', [Result]));
end;

procedure CurPageChanged(CurPageID: Integer);
var
  Problem: Integer;
begin
  if LeavePage <> nil then
    if CurPageID = LeavePage.ID then
      UpdateLeavePage(nil);
  // A warning only: Setup goes on either way (a USB dongle plugged in later works).
  if (CurPageID = BluetoothPage.ID) and not AdapterChecked then begin
    AdapterChecked := True;
    Problem := AdapterProblem;
    if Problem = 3 then
      BluetoothPage.MsgLabel.Caption := L('AdapterWarning') + #13#10#13#10 + BluetoothPage.MsgLabel.Caption;
  end;
end;

// The firmware restart closes Setup without the "Exit Setup?" question.
procedure CancelButtonClick(CurPageID: Integer; var Cancel, Confirm: Boolean);
begin
  if ClosingForFirmware then
    Confirm := False;
end;

// Before any file is copied: installs usbip-win2 when missing.
function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  Result := '';
  if UsbipFailed or not UsbipInstalled then begin
    Result := InstallUsbip;
    UsbipFailed := Result <> '';
  end;
end;

// Ends the app (wair-pods.exe, or the C# version's WPods.exe) from this install folder if Restart Manager did not
// close it.
procedure StopApps;
var
  Code: Integer;
begin
  Exec(PowerShell, '-NoProfile -NonInteractive -Command "Get-Process wair-pods, WPods -ErrorAction Ignore | ' +
    'Where-Object { $_.Path -eq ' + PSString(ExpandConstant('{app}\wair-pods.exe')) + ' -or $_.Path -eq ' +
    PSString(ExpandConstant('{app}\WPods.exe')) + ' } | ' +
    'ForEach-Object { $_.Kill(); $_.WaitForExit(10000) | Out-Null }"', '', SW_HIDE, ewWaitUntilTerminated, Code);
end;

// Moves "start with Windows" of the C# version (HKCU Run value WPods, which starts its WPods.exe) to the app's own
// value; never for an update the service runs (as SYSTEM, HKCU is not the user's).
function MovesStartup: Boolean;
begin
  Result := LegacyInstall and not FromService;
end;

function MoveStartupParams(Param: String): String;
begin
  Result := '-NoProfile -NonInteractive -Command "' +
    '$k = ''HKCU:\Software\Microsoft\Windows\CurrentVersion\Run''; ' +
    '$v = (Get-ItemProperty -LiteralPath $k -Name WPods -ErrorAction Ignore).WPods; ' +
    'if ($v -and $v.ToLower().Contains(' + PSString(Lowercase(ExpandConstant('{app}\WPods.exe'))) + ')) { ' +
    'Remove-ItemProperty -LiteralPath $k -Name WPods; ' +
    'Start-Process -FilePath ' + PSString(ExpandConstant('{app}\wair-pods.exe')) +
    ' -ArgumentList ''--register-startup'' -Wait }"';
end;

// WPods 0.2.x left its driver packages or their record behind (drivers.ps1 removes them once it succeeds).
function LegacyDriversLeft: Boolean;
begin
  Result := DirExists(ExpandConstant('{app}\drivers\NTAPD')) or DirExists(ExpandConstant('{app}\drivers\NTA2DPVM')) or
    FileExists(ExpandConstant('{app}\drivers\installed.txt'));
end;

procedure RemoveLegacyDrivers;
var
  Code: Integer;
begin
  WizardForm.StatusLabel.Caption := L('RemovingDrivers');
  if not ExecAndLogOutput(PowerShell, '-NoProfile -NonInteractive -ExecutionPolicy Bypass -File "' +
    ExpandConstant('{app}\drivers\drivers.ps1') + '" -Uninstall', '', SW_HIDE, ewWaitUntilTerminated, Code, nil) then
    SuppressibleMsgBox(LF('DriversStartFailed', [SysErrorMessage(Code)]), mbError, MB_OK, IDOK)
  else if Code = 3010 then
    Log('Old WPods drivers removed; Windows finishes removing them at the next restart.')
  else if Code <> 0 then
    SuppressibleMsgBox(LF('DriversFailed', [IntToStr(Code), ExpandConstant('{log}')]), mbError, MB_OK, IDOK);
end;

// One update step script, given the version this run updates; a failure is only logged.
procedure RunUpdateStep(Script: String);
var
  Code: Integer;
begin
  ExtractTemporaryFile(Script);
  if not ExecAndLogOutput(PowerShell, '-NoProfile -NonInteractive -ExecutionPolicy Bypass -File "' +
    ExpandConstant('{tmp}\' + Script) + '" -PreviousVersion ' + AddQuotes(PreviousVersion), '', SW_HIDE,
    ewWaitUntilTerminated, Code, nil) then
    Log('Could not run ' + Script + ': ' + SysErrorMessage(Code))
  else if Code <> 0 then
    Log(Format('%s exit code: %d', [Script, Code]));
end;

// Updates from before 0.4.3: low latency splits into sound and mic (low-latency.ps1); AirPods without the stereo mic
// get Hands-Free mode back and lose the WPods mic made for them (stereo-mic.ps1). Runs while the service is stopped and
// the app closed; a failure only leaves settings as they were.
procedure RunUpdateSteps;
begin
  if PreviousVersion = '' then
    Exit;
  RunUpdateStep('low-latency.ps1');
  RunUpdateStep('stereo-mic.ps1');
end;

// A failure keeps the app installed. Until the restart usbip-win2 needs, the service only starts with Windows, as a
// takeover before it would leave every Bluetooth device without a working adapter. True when the service is set up.
function InstallService: Boolean;
var
  Code: Integer;
  Params: String;
begin
  Result := False;
  WizardForm.StatusLabel.Caption := L('SettingUpAdapter');
  Params := '--install';
  if UsbipJustInstalled or ServiceWaitsForRestart then
    Params := '--install --no-start';
  if not ExecAndLogOutput(ExpandConstant('{app}\' + ServiceExe), Params, '', SW_HIDE, ewWaitUntilTerminated,
    Code, nil) then
    SuppressibleMsgBox(LF('ServiceStartFailed', [SysErrorMessage(Code)]), mbError, MB_OK, IDOK)
  else if Code <> 0 then
    SuppressibleMsgBox(LF('ServiceFailed', [IntToStr(Code), ExpandConstant('{log}')]), mbError, MB_OK, IDOK)
  else
    Result := True;
end;

// Only migrate shortcuts for this installation. Preserve unrelated links.
procedure MigrateShortcut(const Folder: String);
var
  OldLink, NewLink: String;
  Shell, Shortcut: Variant;
begin
  OldLink := Folder + '\wair-pods.lnk';
  NewLink := Folder + '\super-airpods.lnk';
  if not FileExists(OldLink) then exit;
  try
    Shell := CreateOleObject('WScript.Shell');
    Shortcut := Shell.CreateShortcut(OldLink);
    if CompareText(Shortcut.TargetPath, ExpandConstant('{app}\wair-pods.exe')) <> 0 then exit;
    if not FileExists(NewLink) then begin
      if not RenameFile(OldLink, NewLink) then Log('Could not rename ' + OldLink);
    end else begin
      Shortcut := Shell.CreateShortcut(NewLink);
      if CompareText(Shortcut.TargetPath, ExpandConstant('{app}\wair-pods.exe')) = 0 then
        DeleteFile(OldLink);
    end;
  except
    Log('Shortcut migration skipped: ' + GetExceptionMessage);
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssInstall then begin
    StopApps;
    LogBluetoothDevices('install: before');
    LegacyInstall := FileExists(ExpandConstant('{app}\WPods.exe')) or
      FileExists(ExpandConstant('{app}\' + LegacyServiceExe));
    if FileExists(ExpandConstant('{app}\' + LegacyServiceExe)) then
      HandOverLegacyService
    else if not MoveServiceFilesAside then
      StopService;
  end else if CurStep = ssPostInstall then begin
    MigrateShortcut(ExpandConstant('{autoprograms}'));
    MigrateShortcut(ExpandConstant('{autodesktop}'));
    FilesInstalled := True;
    // Old drivers go before Test Mode does: a test-signed driver left behind would fail to load without it.
    if LegacyDriversLeft then
      RemoveLegacyDrivers;
    // The old service still runs from the renamed files: restart it as the new one.
    StopService;
    RunUpdateSteps;
    // From the C# version, a failure leaves the service pointing at the removed WPods.Service.exe with the adapter on
    // WinUSB: the old service then goes, so Bluetooth works on Windows' own driver until Setup runs again.
    if not InstallService and LegacyStopped then
      UninstallLegacyCopy;
    if LeavePage <> nil then
      if LeaveTestModeBox.Checked and not TestModeTurnedOff then begin
        WizardForm.StatusLabel.Caption := L('TurningTestModeOff');
        LeaveTestMode(True);
      end;
    // Reset the legacy preference even on an upgrade.
    if not RegWriteDWordValue(HKLM64, 'SOFTWARE\WPods\Service', 'AutoUpdate', 0) then
      Log('Could not reset legacy AutoUpdate.');
  end;
end;

// A cancelled or failed install rolled back the new service files: the old service keeps running from the files moved
// aside, and gets them back under their names, or it would not start again after a restart. An update from the C#
// version restarts (or removes) the C# service it stopped.
procedure DeinitializeSetup;
begin
  if FilesInstalled then
    Exit;
  MoveServiceFilesBack;
  if LegacyStopped then
    RestoreLegacyService;
end;

// Offers the restart usbip-win2 needs before Bluetooth works through wair-pods; never for an update the service runs.
function NeedRestart: Boolean;
begin
  Result := (UsbipJustInstalled or ServiceWaitsForRestart) and not FromService;
end;

// Keeps the service running until the end of uninstall: its files are copied to {tmp}\svc, which UninstallService
// runs at the end, and the open ones moved aside. False when that failed; the service is then removed first.
function KeepServiceForLater: Boolean;
var
  Names: TArrayOfString;
  I: Integer;
  Dir: String;
begin
  Result := FileExists(ExpandConstant('{app}\' + ServiceExe));
  if not Result then
    Exit;
  Dir := ExpandConstant('{tmp}\svc');
  ForceDirectories(Dir);
  Names := ServiceFiles;
  for I := 0 to GetArrayLength(Names) - 1 do
    if FileExists(ExpandConstant('{app}\') + Names[I]) and
      not FileCopy(ExpandConstant('{app}\') + Names[I], Dir + '\' + Names[I], False) then begin
      Log('Could not copy ' + Names[I] + ' for the late service removal.');
      Result := False;
      Exit;
    end;
  Result := MoveServiceFilesAside;
end;

// Stops and deletes the wair-pods service, which gives the Bluetooth adapter back to Windows' own driver. If that
// fails, it still tries to give the adapter back (--restore-native). AdapterRestored stays False when both fail.
procedure UninstallService(const Exe: String);
var
  Code, RestoreCode: Integer;
begin
  AdapterRestored := True;
  if not FileExists(Exe) then begin
    // No service program but a registered service: nothing here can give the adapter back.
    AdapterRestored := not ServiceRegistered;
    if not AdapterRestored then begin
      Log(ServiceExe + ' is missing but the service is registered: the adapter cannot be given back.');
      SuppressibleMsgBox(L('UninstallMissingFile'), mbError, MB_OK, IDOK);
    end;
    Exit;
  end;
  if Exec(Exe, '--uninstall', '', SW_HIDE, ewWaitUntilTerminated, Code) and (Code = 0) then
    Exit;
  Log(Format('%s --uninstall failed (code %d).', [ServiceExe, Code]));
  if not Exec(Exe, '--restore-native', '', SW_HIDE, ewWaitUntilTerminated, RestoreCode) then
    RestoreCode := 1;
  AdapterRestored := RestoreCode = 0;
  if AdapterRestored then
    SuppressibleMsgBox(LF('UninstallServiceRemoved', [IntToStr(Code)]), mbError, MB_OK, IDOK)
  else begin
    Log(Format('%s --restore-native failed (code %d).', [ServiceExe, RestoreCode]));
    SuppressibleMsgBox(LF('UninstallRestoreFailed', [IntToStr(Code)]), mbError, MB_OK, IDOK);
  end;
end;

// Removes usbip-win2 when Setup installed it, and only once the adapter is back on Windows' own driver.
procedure UninstallUsbip;
var
  Code: Integer;
  Uninstaller: String;
begin
  if not WPodsFlag('UsbipInstalledByWPods') then
    Exit;
  if not AdapterRestored then begin
    UsbipKept := True;
    Exit;
  end;
  Uninstaller := ExpandConstant('{commonpf64}\USBip\unins000.exe');
  if not FileExists(Uninstaller) then
    Exit;
  UsbipRemoved := Exec(Uninstaller, '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART', '', SW_HIDE, ewWaitUntilTerminated,
    Code) and (Code = 0);
  if not UsbipRemoved then begin
    UsbipKept := True;
    Log(Format('Could not uninstall usbip-win2 (code %d).', [Code]));
    SuppressibleMsgBox(LF('UninstallUsbipFailed', [IntToStr(Code)]), mbError, MB_OK, IDOK);
  end;
end;

// Deletes the HKCU Run value Name when it starts Exe from this install folder.
procedure DeleteRunValue(const Name, Exe: String);
var
  Startup: String;
begin
  if RegQueryStringValue(HKCU, RunKey, Name, Startup) and
    (Pos(Lowercase(ExpandConstant('{app}\') + Exe), Lowercase(Startup)) > 0) then
    RegDeleteValue(HKCU, RunKey, Name);
end;

// The in-app entry has already offered a backup in the signed-in user's session.
function InitializeUninstall(): Boolean;
var
  Code, I: Integer;
  Exe: String;
begin
  Result := True;
  if UninstallSilent then exit;
  for I := 1 to ParamCount do
    if CompareText(ParamStr(I), '/HEARTCHECKED') = 0 then exit;
  // The app distinguishes an empty archive from an unreadable one before continuing.
  Exe := ExpandConstant('{app}\wair-pods.exe');
  if FileExists(Exe) then begin
    if Exec(Exe, '--backup-before-uninstall --lang ' + L('Locale'), ExpandConstant('{app}'), SW_SHOWNORMAL,
        ewWaitUntilTerminated, Code) then begin
      Result := Code = 0;
      exit;
    end;
  end;
  Result := MsgBox(L('BackupFailed'), mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  ReplugCode: Integer;
begin
  if CurUninstallStep = usUninstall then begin
    RemoveSettings := SuppressibleMsgBox(L('RemoveSettings'), mbConfirmation, MB_YESNO or MB_DEFBUTTON2, IDNO) = IDYES;
    StopApps;
    LogBluetoothDevices('uninstall: before');
    // The service (and Bluetooth through it) keeps running until the end; if its files cannot be kept for that, it
    // goes now, before [UninstallRun] and the files.
    ServiceKeptForLater := KeepServiceForLater;
    if not ServiceKeptForLater then
      UninstallService(ExpandConstant('{app}\' + ServiceExe));
  end else if CurUninstallStep = usPostUninstall then begin
    if ServiceKeptForLater then begin
      UninstallService(ExpandConstant('{tmp}\svc\' + ServiceExe));
      DeleteServiceFilesAside;
    end;
    LogBluetoothDevices('uninstall: adapter back on its own driver');
    // {localappdata} and HKCU belong to the account Uninstall runs as (the signed-in user when they approve the
    // UAC prompt themselves; the admin's when another account elevates it). The C# version's value may be left too.
    DeleteRunValue('wair-pods', 'wair-pods.exe');
    DeleteRunValue('WPods', 'WPods.exe');
    if RemoveSettings then begin
      DelTree(ExpandConstant('{localappdata}\WPods'), True, True, True);
      RegDeleteValue(HKCU, 'SOFTWARE\WPods', 'AutoUpdate');
      RegDeleteKeyIfEmpty(HKCU, 'SOFTWARE\WPods');
    end;
    UninstallUsbip;
    // The native driver sets paired devices up while usbip-win2 still removes the virtual adapter's nodes, which can
    // leave one failed ("driver error"); a re-plug sets them all up again.
    if UsbipRemoved and ServiceKeptForLater then
      Exec(ExpandConstant('{tmp}\svc\' + ServiceExe), '--replug', '', SW_HIDE, ewWaitUntilTerminated, ReplugCode);
    LogBluetoothDevices('uninstall: after usbip-win2');
    // Offer to undo the Test Mode WPods 0.2.x turned on (its drivers are gone by now).
    if TestSigningByWPods then begin
      if SuppressibleMsgBox(L('UninstallTestMode'), mbConfirmation, MB_YESNO or MB_DEFBUTTON2, IDNO) = IDYES then
        TurnTestSigningOff(True);
    end;
    // Drop the marker key whatever the answer; keep only the usbip-win2 record while usbip-win2 stays.
    if UsbipKept then
      DeleteTestSigningMarker
    else
      RegDeleteKeyIncludingSubkeys(HKLM64, WPodsKey);
  end;
end;
