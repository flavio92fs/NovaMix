#pragma once
int autostartSelfTest(){
 int failed=0;auto expect=[&](bool value){if(!value)++failed;};
 const std::wstring executable=L"C:\\Program Files\\NovaMix\\Cuffie Ω.exe";
 expect(autostart::command(executable)==L"\"C:\\Program Files\\NovaMix\\Cuffie Ω.exe\" --background");
 expect(autostart::command(L"relative.exe").empty()&&autostart::command(L"C:\\bad\"path.exe").empty());
 expect(autostart::command(L"C:\\"+std::wstring(260,L'x')+L".exe").empty());
 const auto keyPath=L"Software\\NovaMix.StartupSelfTest."+std::to_wstring(GetCurrentProcessId())+L"."+std::to_wstring(GetTickCount64());
 autostart::Key testKey;DWORD disposition=0;
 auto created=RegCreateKeyExW(HKEY_CURRENT_USER,keyPath.c_str(),0,nullptr,0,KEY_ALL_ACCESS,nullptr,&testKey.handle,&disposition);
 if(created!=ERROR_SUCCESS||disposition!=REG_CREATED_NEW_KEY)return 1;
 expect(!autostart::read(executable,keyPath.c_str()).enabled);
 const wchar_t sentinel[]=L"untouched";
 expect(RegSetValueExW(testKey.handle,L"OtherApp",0,REG_SZ,reinterpret_cast<const BYTE*>(sentinel),sizeof(sentinel))==ERROR_SUCCESS);
 expect(autostart::set(true,executable,keyPath.c_str())==ERROR_SUCCESS);
 expect(autostart::read(executable,keyPath.c_str()).enabled);
 expect(autostart::read(L"C:\\Other\\NovaMix.exe",keyPath.c_str()).otherCopy);
 expect(autostart::set(true,L"invalid",keyPath.c_str())==ERROR_INVALID_PARAMETER);
 expect(autostart::read(executable,keyPath.c_str()).enabled);
 expect(autostart::set(false,executable,keyPath.c_str())==ERROR_SUCCESS);
 expect(!autostart::read(executable,keyPath.c_str()).enabled);
 expect(autostart::set(false,executable,keyPath.c_str())==ERROR_SUCCESS);
 wchar_t kept[32]{};DWORD bytes=sizeof(kept);
 expect(RegGetValueW(HKEY_CURRENT_USER,keyPath.c_str(),L"OtherApp",RRF_RT_REG_SZ,nullptr,kept,&bytes)==ERROR_SUCCESS&&std::wstring(kept)==sentinel);
 DWORD invalid=1;RegSetValueExW(testKey.handle,autostart::valueName,0,REG_DWORD,reinterpret_cast<const BYTE*>(&invalid),sizeof(invalid));
 expect(autostart::read(executable,keyPath.c_str()).error!=ERROR_SUCCESS);
 expect(autostart::set(false,executable,keyPath.c_str())==ERROR_SUCCESS);
 RegCloseKey(testKey.handle);testKey.handle=nullptr;
 expect(RegDeleteKeyW(HKEY_CURRENT_USER,keyPath.c_str())==ERROR_SUCCESS);
 std::ofstream(fs::path(exeDir())/L"test-autostart.txt")<<(failed?"FAIL ":"PASS ")<<failed<<" failures; quoted Unicode path, enable/read/disable, idempotency, invalid input and unrelated-value preservation; isolated temporary registry key only\n";
 return failed?1:0;
}
