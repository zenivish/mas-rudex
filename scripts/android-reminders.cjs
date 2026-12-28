// Tauri regenerates gen/android on a clean checkout. Run after android init.
const fs = require('node:fs')
const path = require('node:path')
const main = path.resolve(__dirname, '../src-tauri/gen/android/app/src/main')
const file = path.join(main,'AndroidManifest.xml')
let xml = fs.readFileSync(file,'utf8')
const receiver = 'id.masrudex.desktop.AgendaReceiver'
if (!xml.includes(receiver)) {
  if (!xml.includes('<application') || !xml.includes('</application>')) throw Error('Manifest Android tidak dikenali')
  xml = xml.replace('<application', `<uses-permission android:name="android.permission.POST_NOTIFICATIONS"/>
    <uses-permission android:name="android.permission.RECEIVE_BOOT_COMPLETED"/>
    <uses-permission android:name="android.permission.SCHEDULE_EXACT_ALARM"/>
    <application`).replace('</application>',`
        <receiver android:name="${receiver}" android:exported="false">
            <intent-filter>
                <action android:name="android.intent.action.BOOT_COMPLETED"/>
                <action android:name="android.intent.action.MY_PACKAGE_REPLACED"/>
                <action android:name="android.app.action.SCHEDULE_EXACT_ALARM_PERMISSION_STATE_CHANGED"/>
            </intent-filter>
        </receiver>
    </application>`)
  fs.writeFileSync(file,xml)
}
const dir = path.join(main,'java/id/masrudex/desktop')
fs.mkdirSync(dir,{recursive:true})
fs.copyFileSync(path.resolve(__dirname,'../src-tauri/android/ReminderPlugin.kt'),path.join(dir,'ReminderPlugin.kt'))
