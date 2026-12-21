#pragma once
#include <windows.h>
#include <filesystem>
#include <iterator>
#include <string>

namespace autostart {
inline constexpr const wchar_t* runKey=L"Software\\Microsoft\\Windows\\CurrentVersion\\Run";
inline constexpr const wchar_t* valueName=L"NovaMix";
struct Status {bool enabled=false,otherCopy=false;LSTATUS error=ERROR_SUCCESS;};
struct Key {HKEY handle=nullptr;~Key(){if(handle)RegCloseKey(handle);}};

inline std::wstring command(const std::wstring& executable){
 if(executable.empty()||!std::filesystem::path(executable).is_absolute()||
    executable.find_first_of(L"\"\r\n")!=std::wstring::npos||executable.find(L'\0')!=std::wstring::npos)return {};
 auto result=L"\""+executable+L"\" --background";
 return result.size()<=260?result:std::wstring{};
}
inline const std::wstring& executable(){
 static const std::wstring path=[](){wchar_t value[32768]{};auto length=GetModuleFileNameW(nullptr,value,DWORD(std::size(value)));return length&&length<std::size(value)?std::wstring(value,length):std::wstring{};}();
 return path;
}
inline Status read(const std::wstring& executablePath,const wchar_t* keyPath=runKey){
 auto expected=command(executablePath);if(expected.empty())return {false,false,ERROR_INVALID_PARAMETER};
 wchar_t value[4096]{};DWORD bytes=sizeof(value);
 auto error=RegGetValueW(HKEY_CURRENT_USER,keyPath,valueName,RRF_RT_REG_SZ|RRF_RT_REG_EXPAND_SZ,nullptr,value,&bytes);
 if(error==ERROR_FILE_NOT_FOUND||error==ERROR_PATH_NOT_FOUND)return {};
 if(error!=ERROR_SUCCESS)return {false,false,error};
 std::wstring actual(value);
 const std::wstring suffix=L" --background";
 bool matching=actual.size()==expected.size()&&actual.size()>=suffix.size()&&
  actual.compare(actual.size()-suffix.size(),suffix.size(),suffix)==0&&
  CompareStringOrdinal(actual.data(),int(actual.size()-suffix.size()),expected.data(),int(expected.size()-suffix.size()),TRUE)==CSTR_EQUAL;
 return {matching,!matching&&!actual.empty(),ERROR_SUCCESS};
}
inline LSTATUS set(bool enabled,const std::wstring& executablePath,const wchar_t* keyPath=runKey){
 Key key;LSTATUS error;
 if(enabled){
  auto value=command(executablePath);if(value.empty())return ERROR_INVALID_PARAMETER;
  error=RegCreateKeyExW(HKEY_CURRENT_USER,keyPath,0,nullptr,0,KEY_SET_VALUE,nullptr,&key.handle,nullptr);
  if(error!=ERROR_SUCCESS)return error;
  error=RegSetValueExW(key.handle,valueName,0,REG_SZ,reinterpret_cast<const BYTE*>(value.c_str()),DWORD((value.size()+1)*sizeof(wchar_t)));
 }else{
  error=RegOpenKeyExW(HKEY_CURRENT_USER,keyPath,0,KEY_SET_VALUE,&key.handle);
  if(error==ERROR_FILE_NOT_FOUND||error==ERROR_PATH_NOT_FOUND)return ERROR_SUCCESS;
  if(error!=ERROR_SUCCESS)return error;
  error=RegDeleteValueW(key.handle,valueName);
  if(error==ERROR_FILE_NOT_FOUND)error=ERROR_SUCCESS;
 }
 if(error!=ERROR_SUCCESS)return error;
 if(!enabled)return ERROR_SUCCESS;
 auto current=read(executablePath,keyPath);
 return current.error!=ERROR_SUCCESS?current.error:current.enabled==enabled?ERROR_SUCCESS:ERROR_WRITE_FAULT;
}
}
