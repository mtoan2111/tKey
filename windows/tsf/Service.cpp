// SPDX-License-Identifier: GPL-2.0-or-later
// A foreground TSF keyboard text service. Never synthesizes keys or changes
// the global selection in order to replace text.
#define WIN32_LEAN_AND_MEAN
#define NOMINMAX
#include <windows.h>
#include <ole2.h>
#include <initguid.h>
#include <msctf.h>
#include <inputscope.h>
#include <new>
#include <wchar.h>
#include "../../native/session.h"

#if defined(__MINGW32__)
// The MinGW headers in Zig 0.13 call DependentLoadFlags Reserved1.
// Provide the same System32 dependency search policy as the MSVC build.
constexpr IMAGE_LOAD_CONFIG_DIRECTORY loadConfig(){
    IMAGE_LOAD_CONFIG_DIRECTORY value{};
    value.Size=sizeof value;
    value.Reserved1=LOAD_LIBRARY_SEARCH_SYSTEM32;
    return value;
}
extern "C" const IMAGE_LOAD_CONFIG_DIRECTORY _load_config_used=loadConfig();
#endif

namespace {
#ifdef TKEY_VNI
constexpr bool vni = true;
constexpr CLSID cls = {0xdd1b1b59,0xd3cb,0x46bb,{0xb3,0x82,0x86,0x66,0x8a,0x1c,0x5f,0x9a}};
constexpr GUID profile = {0x0dbdc62e,0x4d88,0x492d,{0x99,0x37,0x0b,0x82,0x8e,0x73,0x8a,0xbd}};
constexpr WCHAR label[] = L"tKey E10 VNI";
#else
constexpr bool vni = false;
constexpr CLSID cls = {0x0f82ee75,0x7155,0x4ce7,{0x84,0x85,0x35,0x95,0xd1,0x64,0x7a,0x93}};
constexpr GUID profile = {0x9da4488a,0x9486,0x4eb7,{0xbb,0x60,0x2b,0x7a,0x08,0x24,0x25,0x69}};
constexpr WCHAR label[] = L"tKey E10 Telex";
#endif
constexpr LANGID language = MAKELANGID(LANG_VIETNAMESE, SUBLANG_DEFAULT);
HMODULE module;
LONG objects = 0;

template<class T> struct Ptr {
    T *p = nullptr;
    Ptr() = default;
    Ptr(const Ptr&) = delete;
    Ptr& operator=(const Ptr&) = delete;
    ~Ptr(){ reset(); }
    void reset(T *next = nullptr){
        if (next) next->AddRef();
        T *old = p;
        p = next;
        if (old) old->Release();
    }
    T *operator->() const {return p;}
    void **out(){return reinterpret_cast<void**>(&p);}
};
struct Lifetime {
    LONG refs = 1;
    Lifetime(){InterlockedIncrement(&objects);}
    ~Lifetime(){InterlockedDecrement(&objects);}
};
#define COUNTED() \
 ULONG STDMETHODCALLTYPE AddRef() override {return InterlockedIncrement(&refs);} \
 ULONG STDMETHODCALLTYPE Release() override {LONG n=InterlockedDecrement(&refs); if(!n) delete this; return n;}

struct Selection {
    TF_SELECTION items[2]{};
    ~Selection(){ for(auto& item:items) if(item.range) item.range->Release(); }
    ITfRange *read(ITfContext *ctx,TfEditCookie cookie){
        ULONG count=0;
        BOOL empty=FALSE;
        if(ctx->GetSelection(cookie,0,2,items,&count)!=S_OK || count!=1 ||
           !items[0].range || items[0].style.fInterimChar ||
           items[0].range->IsEmpty(cookie,&empty)!=S_OK || !empty) return nullptr;
        return items[0].range;
    }
};
struct Value {
    VARIANT data;
    Value(){VariantInit(&data);}
    ~Value(){VariantClear(&data);}
};

bool enabled(ITfContext *ctx){
    TF_STATUS status{};
    if(ctx->GetStatus(&status)!=S_OK ||
       (status.dwDynamicFlags & (TF_SD_READONLY|TF_SD_LOADING)) ||
       (status.dwStaticFlags & (TF_SS_TRANSITORY|TF_SS_REGIONS))) return false;
    Ptr<ITfCompartmentMgr> mgr;
    if(ctx->QueryInterface(IID_ITfCompartmentMgr,mgr.out())!=S_OK) return false;
    const GUID *flags[]={&GUID_COMPARTMENT_KEYBOARD_DISABLED,&GUID_COMPARTMENT_EMPTYCONTEXT};
    for(auto key:flags){
        Ptr<ITfCompartment> item;
        Value value;
        if(mgr->GetCompartment(*key,&item.p)!=S_OK || FAILED(item->GetValue(&value.data)) ||
           (value.data.vt!=VT_EMPTY && (value.data.vt!=VT_I4 || value.data.lVal))) return false;
    }
    return true;
}

bool ordinary(ITfContext *ctx,TfEditCookie ec,ITfRange *at){
    Ptr<ITfReadOnlyProperty> prop;
    Value v;
    if(ctx->GetAppProperty(GUID_PROP_INPUTSCOPE,&prop.p)!=S_OK || !prop.p ||
       FAILED(prop->GetValue(ec,at,&v.data))) return false;
    if(v.data.vt==VT_EMPTY) {
        // A missing scope is not proof of a normal text field. Permit only
        // a verified native Edit that does not use a password style.
        Ptr<ITfContextView> view;
        HWND window=nullptr;
        WCHAR type[32]{};
        return ctx->GetActiveView(&view.p)==S_OK && view->GetWnd(&window)==S_OK &&
            window && window==GetFocus() && GetClassNameW(window,type,32) &&
            !lstrcmpiW(type,L"Edit") &&
            !(GetWindowLongW(window,GWL_STYLE)&(ES_PASSWORD|ES_READONLY|ES_NUMBER));
    }
    if(v.data.vt!=VT_UNKNOWN || !v.data.punkVal) return false;
    Ptr<ITfInputScope> scope;
    if(v.data.punkVal->QueryInterface(IID_ITfInputScope,scope.out())!=S_OK) return false;
    InputScope *values=nullptr;
    UINT count=0;
    bool ok=scope->GetInputScopes(&values,&count)==S_OK && values && count && count<=64;
    for(UINT i=0;ok && i<count;++i){
        const int s=values[i];
        ok=s==IS_DEFAULT || s==IS_TEXT || s==IS_CHAT || s==IS_SEARCH || s==68;
    }
    CoTaskMemFree(values);
    return ok;
}

struct Snapshot {
    WCHAR text[TK9_CAP]{};
    LONG left=0,right=0,position=-1;
    // Zero denotes a proven document boundary. A successful zero-width
    // shift alone may also mean the provider stopped at an internal boundary.
    WCHAR next=0xffff;
    bool read(ITfContext *ctx,ITfRange *point,TfEditCookie ec){
        Ptr<ITfRangeACP> acp;
        LONG length=0;
        if(point->QueryInterface(IID_ITfRangeACP,acp.out())==S_OK &&
           (acp->GetExtent(&position,&length)!=S_OK || position<0 || length)) return false;
        Ptr<ITfRange> range;
        LONG moved=0;
        if(point->Clone(&range.p)!=S_OK ||
           range->ShiftStart(ec,-TK9_LEFT,&moved,nullptr)!=S_OK || moved>0 || moved < -TK9_LEFT)
            return false;
        left=-moved;
        if(position>=0 && left!=(position<TK9_LEFT ? position : TK9_LEFT)) return false;
        if(range->ShiftEnd(ec,1,&right,nullptr)!=S_OK || right<0 || right>1) return false;
        ULONG count=0;
        if(range->GetText(ec,0,text,TK9_CAP,&count)!=S_OK || count!=ULONG(left+right)) return false;
        for(ULONG i=0;i<count;++i) if(!text[i] || text[i]==0xfffc) return false;
        if(right) next=text[left];
        else {
            Ptr<ITfRange> end;
            BOOL equal=FALSE;
            if(ctx->GetEnd(ec,&end.p)==S_OK && end.p &&
               point->IsEqualStart(ec,end.p,TF_ANCHOR_END,&equal)==S_OK && equal)
                next=0;
        }
        return true;
    }
    bool same(const Snapshot &other) const {
        return next==other.next && left==other.left && right==other.right && position==other.position &&
               !memcmp(text,other.text,(left+right)*sizeof(WCHAR));
    }
};

struct Service;
struct Edit final: ITfEditSession,Lifetime {
    Service *owner;
    Ptr<ITfContext> ctx;
    unsigned long long epoch;
    uint32_t key;
    bool attempted=false, planned=false;
    Edit(Service *,ITfContext *,uint32_t);
    ~Edit();
    COUNTED()
    HRESULT STDMETHODCALLTYPE QueryInterface(REFIID id,void **out) override {
        if(!out) return E_POINTER;
        *out=nullptr;
        if(id!=IID_IUnknown && id!=IID_ITfEditSession) return E_NOINTERFACE;
        *out=static_cast<ITfEditSession*>(this); AddRef(); return S_OK;
    }
    HRESULT STDMETHODCALLTYPE DoEditSession(TfEditCookie ec) override;
};
uint32_t letter(WPARAM key){
    auto pressed=[](int k){return GetKeyState(k)<0;};
    if(pressed(VK_CONTROL)||pressed(VK_MENU)||pressed(VK_LWIN)||pressed(VK_RWIN)) return 0;
    if(key==VK_BACK && !pressed(VK_SHIFT)) return 8;
    if(key>='A' && key<='Z')
        return UINT(key)+((pressed(VK_SHIFT)!=bool(GetKeyState(VK_CAPITAL)&1)) ? 0:32);
    if(vni && key>='0' && key<='9' && !pressed(VK_SHIFT)) return UINT(key);
    return 0;
}
struct Service final: ITfTextInputProcessor,ITfKeyEventSink,Lifetime {
    Ptr<ITfThreadMgr> manager;
    Ptr<ITfContext> context;
    TfClientId id=0;
    TK9Session *word=tk9_new(vni);
    unsigned long long epoch=0;
    LONG expected=-1;
    bool busy=false, focused=false;
    TKSource *source=nullptr;
    static bool sharedNamespace(){
        // Named objects in an AppContainer may be private to that sandbox.
        // Do not announce readiness if the desktop hook cannot see it.
        HANDLE token=nullptr;
        if(!OpenProcessToken(GetCurrentProcess(),TOKEN_QUERY,&token)) return false;
        DWORD value=0,size=0;
        BOOL ok=GetTokenInformation(token,TokenIsAppContainer,&value,sizeof(value),&size);
        CloseHandle(token);
        return ok && size==sizeof(value) && !value;
    }
    void foreground(bool active){
        if(!active){tk_source_stop(source);source=nullptr;}
        else if(!source && sharedNamespace()) source=tk_source_start(vni,GetCurrentThreadId());
    }
    ~Service(){foreground(false);tk9_free(word);}
    void forget(){++epoch; expected=-1;tk9_reset(word);}
    COUNTED()
    HRESULT STDMETHODCALLTYPE QueryInterface(REFIID iid,void **out) override {
        if(!out) return E_POINTER;
        *out=nullptr;
        if(iid==IID_IUnknown || iid==IID_ITfTextInputProcessor) *out=static_cast<ITfTextInputProcessor*>(this);
        else if(iid==IID_ITfKeyEventSink) *out=static_cast<ITfKeyEventSink*>(this);
        else return E_NOINTERFACE;
        AddRef();return S_OK;
    }
    HRESULT STDMETHODCALLTYPE Activate(ITfThreadMgr *mgr,TfClientId tid) override {
        if(!mgr || manager.p) return E_UNEXPECTED;
        Ptr<ITfKeystrokeMgr> keys;
        HRESULT hr=mgr->QueryInterface(IID_ITfKeystrokeMgr,keys.out());
        if(FAILED(hr)) return hr;
        manager.reset(mgr);id=tid;focused=true;
        hr=keys->AdviseKeyEventSink(tid,this,TRUE);
        if(FAILED(hr)){foreground(false);manager.reset();id=0;}
        else foreground(focused);
        return hr;
    }
    HRESULT STDMETHODCALLTYPE Deactivate() override {
        forget();
        Ptr<ITfKeystrokeMgr> keys;
        if(manager.p && SUCCEEDED(manager->QueryInterface(IID_ITfKeystrokeMgr,keys.out())))
            keys->UnadviseKeyEventSink(id);
        foreground(false);context.reset();manager.reset();id=0;
        return S_OK;
    }
    HRESULT STDMETHODCALLTYPE OnSetFocus(BOOL active) override {
        focused=active && manager.p;
        forget();context.reset();foreground(focused);return S_OK;
    }
    uint32_t candidate(ITfContext *ctx,WPARAM k,LPARAM flags) {
        // Bit 30 marks a key already down. Its original press might have
        // belonged to gameplay, before this service was given ownership.
        if(!ctx || !focused || busy || !manager.p ||
           (k!=VK_BACK && (flags & (1L<<30))) || !tk_source_allowed(source)) return 0;
        return letter(k);
    }
    HRESULT STDMETHODCALLTYPE OnTestKeyDown(ITfContext* ctx,WPARAM k,LPARAM flags,BOOL* eat) override {
        if(!eat) return E_POINTER;
        *eat=candidate(ctx,k,flags)!=0;
        if(!*eat && k!=VK_SHIFT && k!=VK_LSHIFT && k!=VK_RSHIFT) forget();
        return S_OK;
    }
    HRESULT STDMETHODCALLTYPE OnKeyDown(ITfContext *ctx,WPARAM k,LPARAM flags,BOOL *eat) override {
        if(!eat) return E_POINTER;
        *eat=FALSE;
        uint32_t key=candidate(ctx,k,flags);
        if(!key){forget();return S_OK;}
        busy=true;
        if(ctx!=context.p){forget();context.reset(ctx);}
        Edit *edit=new(std::nothrow) Edit(this,ctx,key);
        if(edit){
            HRESULT inner=E_FAIL;
            HRESULT hr=ctx->RequestEditSession(id,edit,TF_ES_SYNC|TF_ES_READWRITE,&inner);
            // A rejected lock leaves the event untouched. Never send a
            // delayed second edit after a write whose outcome is unknown.
            *eat=edit->attempted;
            if(hr!=S_OK || !edit->planned || inner!=S_OK) forget();
            edit->Release();
        }else forget();
        busy=false;
        return S_OK;
    }
    HRESULT STDMETHODCALLTYPE OnKeyUp(ITfContext*,WPARAM,LPARAM,BOOL *eat) override {
        if(!eat) return E_POINTER;
        *eat=FALSE;return S_OK;
    }
    HRESULT STDMETHODCALLTYPE OnTestKeyUp(ITfContext *c,WPARAM k,LPARAM l,BOOL *eat) override {
        return OnKeyUp(c,k,l,eat);
    }
    HRESULT STDMETHODCALLTYPE OnPreservedKey(ITfContext*,REFGUID,BOOL *eat) override {
        if(!eat) return E_POINTER;
        forget();*eat=FALSE;return S_OK;
    }
    bool current(ITfContext *c,unsigned long long token){
        Ptr<ITfDocumentMgr> doc;
        Ptr<ITfContext> top;
        return token==epoch && busy && manager.p && context.p==c &&
            manager->GetFocus(&doc.p)==S_OK && doc.p && doc->GetTop(&top.p)==S_OK &&
            top.p==c && token==epoch && tk_source_allowed(source);
    }
};
Edit::Edit(Service *s,ITfContext *c,uint32_t k):owner(s),epoch(s->epoch),key(k){
    owner->AddRef();ctx.reset(c);
}
Edit::~Edit(){owner->Release();}
HRESULT Edit::DoEditSession(TfEditCookie ec){
    auto valid=[&]{return owner->current(ctx.p,epoch);};
    if(planned || !valid() || !enabled(ctx.p)) return S_FALSE;
    Selection selection;
    auto focus=selection.read(ctx.p,ec);
    Snapshot before;
    if(!focus || !ordinary(ctx.p,ec,focus) || !valid() || !before.read(ctx.p,focus,ec) || !valid())
        return S_FALSE;
    if(owner->expected>=0 && before.position!=owner->expected) tk9_reset(owner->word);
    uint16_t left[TK9_CAP]{};
    for(LONG i=0;i<before.left;++i) left[i]=before.text[i];
    TK9Change change{};
    planned=true;
    if(!tk9_plan(owner->word,key,left,before.left,before.next,&change)){
        owner->expected=before.position<0 || before.position>=LONG_MAX-1 ? -1 :
                        before.position+(key==8?-1:1);
        return S_OK;
    }
    if(change.erase>ULONG(before.left) || change.count>TK9_LEFT) return S_FALSE;
    Selection again;
    Snapshot last;
    BOOL same=FALSE;
    auto point=again.read(ctx.p,ec);
    if(!point || point->IsEqualStart(ec,focus,TF_ANCHOR_START,&same)!=S_OK || !same ||
       !enabled(ctx.p) || !ordinary(ctx.p,ec,point) || !valid() ||
       !last.read(ctx.p,point,ec) || !last.same(before)) return S_FALSE;
    LONG moved=0,delta=-LONG(change.erase);
    Ptr<ITfRange> target;
    if(point->Clone(&target.p)!=S_OK ||
       target->ShiftStart(ec,delta,&moved,nullptr)!=S_OK || moved!=delta || !valid()) return S_FALSE;
    WCHAR patch[TK9_CAP]{};
    for(ULONG i=0;i<change.count;++i) patch[i]=change.text[i];
    attempted=true;
    HRESULT hr=target->SetText(ec,TF_ST_CORRECTION,patch,change.count);
    if(hr!=S_OK || !valid()) return S_FALSE;
    owner->expected=before.position<0 || before.position>LONG_MAX-TK9_CAP ? -1 :
                    before.position+delta+LONG(change.count);
    // Verify the host retained the insertion point. A changed selection
    // belongs to the application. Do not try to undo its changes.
    Selection after;
    auto now=after.read(ctx.p,ec);
    if(!now || now->IsEqualStart(ec,target.p,TF_ANCHOR_END,&same)!=S_OK || !same) return S_FALSE;
    return S_OK;
}

struct Factory final: IClassFactory,Lifetime {
    COUNTED()
    HRESULT STDMETHODCALLTYPE QueryInterface(REFIID iid,void **out) override {
        if(!out) return E_POINTER;
        *out=nullptr;
        if(iid!=IID_IUnknown && iid!=IID_IClassFactory) return E_NOINTERFACE;
        *out=static_cast<IClassFactory*>(this);AddRef();return S_OK;
    }
    HRESULT STDMETHODCALLTYPE LockServer(BOOL lock) override {
        if(lock) InterlockedIncrement(&objects);else InterlockedDecrement(&objects);
        return S_OK;
    }
    HRESULT STDMETHODCALLTYPE CreateInstance(IUnknown *outer,REFIID iid,void **out) override {
        if(!out) return E_POINTER;
        *out=nullptr;
        if(outer) return CLASS_E_NOAGGREGATION;
        auto s=new(std::nothrow) Service;
        if(!s) return E_OUTOFMEMORY;
        HRESULT hr=s->QueryInterface(iid,out);
        s->Release();
        return hr;
    }
};

// Registration is an explicit operation, never part of loading the DLL.
// Refuse to overwrite an existing registration or remove someone else's DLL.
// Machine registrations must identify the actual file in a protected
// installation directory. Do not persist a path through a junction.
// Signature and directory ACL checks remain the installer's responsibility.
// Paths are compared ordinally: a linguistic comparison can ignore or fold
// characters that the file system treats as different.
static bool samePath(const WCHAR *a,const WCHAR *b){
    return CompareStringOrdinal(a,-1,b,-1,TRUE)==CSTR_EQUAL;
}
bool machineLocation(const WCHAR *path){
    auto resolve=[](const WCHAR *input,WCHAR *out)->bool {
        HANDLE file=CreateFileW(input,FILE_READ_ATTRIBUTES,FILE_SHARE_READ|FILE_SHARE_WRITE|FILE_SHARE_DELETE,
                                nullptr,OPEN_EXISTING,FILE_FLAG_BACKUP_SEMANTICS,nullptr);
        if(file==INVALID_HANDLE_VALUE) return false;
        DWORD size=GetFinalPathNameByHandleW(file,out,MAX_PATH,FILE_NAME_NORMALIZED|VOLUME_NAME_DOS);
        CloseHandle(file);
        return size>4 && size<MAX_PATH && !wcsncmp(out,L"\\\\?\\",4);
    };
    WCHAR actual[MAX_PATH]{};
    if(!resolve(path,actual) || !samePath(path,actual+4)) return false;
    // Include both registry views for a 32-bit server installed under
    // the native Program Files tree. Never accept arbitrary System32 paths.
    const DWORD views[]={KEY_WOW64_64KEY,KEY_WOW64_32KEY,0};
    for(DWORD view:views){
        WCHAR folder[MAX_PATH]{},root[MAX_PATH]{};
        DWORD bytes=sizeof folder;
        HKEY location=nullptr;
        if(RegOpenKeyExW(HKEY_LOCAL_MACHINE,L"SOFTWARE\\Microsoft\\Windows\\CurrentVersion",
                         0,KEY_QUERY_VALUE|view,&location)!=ERROR_SUCCESS) continue;
        LONG status=RegGetValueW(location,nullptr,L"ProgramFilesDir",RRF_RT_REG_SZ,
                                 nullptr,folder,&bytes);
        RegCloseKey(location);
        if(status!=ERROR_SUCCESS || !resolve(folder,root)) continue;
        int n=lstrlenW(root);
        if(n>4 && lstrlenW(actual)>n && actual[n]==L'\\' &&
            CompareStringOrdinal(actual,n,root,n,TRUE)==CSTR_EQUAL) return true;
    }
    return false;
}

struct Registration {
    const WCHAR *step=L"CoInitializeEx";
    HRESULT rollback=S_OK;
};
HRESULT registration(bool install,Registration &report,HKEY scope=HKEY_CURRENT_USER){
    report.step=L"ModulePath";
    WCHAR name[40]{}, path[MAX_PATH]{};
    DWORD size=GetModuleFileNameW(module,path,MAX_PATH);
    if(!size || size>=MAX_PATH || !StringFromGUID2(cls,name,40)) return E_FAIL;
    if(install && scope==HKEY_LOCAL_MACHINE && !machineLocation(path)){
        report.step=L"VerifyMachineLocation";
        return E_ACCESSDENIED;
    }
    WCHAR key[128]=L"Software\\Classes\\CLSID\\";
    lstrcatW(key,name);
    report.step=L"CreateProfiles";
    Ptr<ITfInputProcessorProfiles> list;
    HRESULT hr=CoCreateInstance(CLSID_TF_InputProcessorProfiles,nullptr,CLSCTX_INPROC_SERVER,
                                 IID_ITfInputProcessorProfiles,list.out());
    if(FAILED(hr)) return hr;
    report.step=L"QueryProfileManager";
    Ptr<ITfInputProcessorProfileMgr> profiles;
    hr=list->QueryInterface(IID_ITfInputProcessorProfileMgr,profiles.out());
    if(FAILED(hr)) return hr;
    report.step=L"CreateCategoryManager";
    Ptr<ITfCategoryMgr> categories;
    hr=CoCreateInstance(CLSID_TF_CategoryMgr,nullptr,CLSCTX_INPROC_SERVER,
                        IID_ITfCategoryMgr,categories.out());
    if(FAILED(hr)) return hr;
    HKEY parent=nullptr;
    auto ensureAbsent=[&]()->HRESULT {
        Ptr<IEnumGUID> services;
        HRESULT result=list->EnumInputProcessorInfo(&services.p);
        if(FAILED(result)) return result;
        if(!services.p) return E_UNEXPECTED;
        GUID existing{};
        while((result=services->Next(1,&existing,nullptr))==S_OK)
            if(existing==cls) return HRESULT_FROM_WIN32(ERROR_ALREADY_EXISTS);
        return result==S_FALSE?S_OK:(FAILED(result)?result:E_UNEXPECTED);
    };
    if(!install){
        report.step=L"VerifyOwner";
        WCHAR registered[MAX_PATH]{};
        DWORD bytes=sizeof registered;
        LONG error=RegOpenKeyExW(scope,key,0,KEY_READ|KEY_WRITE,&parent);
        if(error!=ERROR_SUCCESS) return HRESULT_FROM_WIN32(error);
        error=RegGetValueW(parent,L"InprocServer32",nullptr,RRF_RT_REG_SZ,
                            nullptr,registered,&bytes);
        RegCloseKey(parent);
        if(error!=ERROR_SUCCESS || !samePath(registered,path)) return E_ACCESSDENIED;
        report.step=L"UnregisterCategory";
        hr=categories->UnregisterCategory(cls,GUID_TFCAT_TIP_KEYBOARD,cls);
        if(FAILED(hr)) return hr;
        bool removedCategory=hr==S_OK;
        report.step=L"UnregisterProfile";
        hr=profiles->UnregisterProfile(cls,language,profile,0);
        if(FAILED(hr)){
            if(removedCategory)
                report.rollback=categories->RegisterCategory(cls,GUID_TFCAT_TIP_KEYBOARD,cls);
            return hr;
        }
        // Do not erase a shared service or its DLL if the provider still
        // enumerates it. Report the exact phase for installer recovery.
        report.step=L"VerifyRemoval";
        hr=ensureAbsent();
        if(hr!=S_OK){
            // Profile removal may have succeeded only in part.
            report.rollback=hr;
            return hr;
        }
        report.step=L"DeleteCOM";
        // MinGW may evaluate HRESULT_FROM_WIN32 arguments twice.
        error=RegDeleteTreeW(scope,key);
        return HRESULT_FROM_WIN32(error);
    }
    // Profile registrations can outlive a local COM key or belong to
    // another installation. Never adopt or roll back an existing service.
    report.step=L"CheckExistingService";
    hr=ensureAbsent();
    if(hr!=S_OK) return hr;
    report.step=L"CreateCOM";
    DWORD disposition=0;
    LONG error=RegCreateKeyExW(scope,key,0,nullptr,0,KEY_WRITE,
                               nullptr,&parent,&disposition);
    if(error!=ERROR_SUCCESS) return HRESULT_FROM_WIN32(error);
    if(disposition!=REG_CREATED_NEW_KEY){
        RegCloseKey(parent);
        return HRESULT_FROM_WIN32(ERROR_ALREADY_EXISTS);
    }
    const WCHAR apartment[]=L"Apartment";
    error=RegSetKeyValueW(parent,L"InprocServer32",nullptr,REG_SZ,path,(size+1)*sizeof(WCHAR));
    if(error==ERROR_SUCCESS) error=RegSetKeyValueW(parent,L"InprocServer32",L"ThreadingModel",
                                                   REG_SZ,apartment,sizeof apartment);
    RegCloseKey(parent);
    hr=HRESULT_FROM_WIN32(error);
    if(SUCCEEDED(hr)){
        // One registration request for the service and its only profile.
        // No process-local flags and no automatic change of input source.
        report.step=L"RegisterProfile";
        hr=profiles->RegisterProfile(cls,language,profile,label,ARRAYSIZE(label)-1,
                                     path,size,0,nullptr,0,FALSE,0);
        if(hr!=S_OK){
            // Failure can leave a partial TIP. Keep our COM entry for
            // explicit recovery unless enumeration proves it is gone.
            // Never unregister a service solely because its CLSID appeared.
            report.rollback=ensureAbsent();
        } else {
            report.step=L"RegisterCategory";
            hr=categories->RegisterCategory(cls,GUID_TFCAT_TIP_KEYBOARD,cls);
            if(hr!=S_OK) {
                report.rollback=profiles->UnregisterProfile(cls,language,profile,0);
                if(report.rollback==S_OK) report.rollback=ensureAbsent();
            }
        }
    }
    if(hr!=S_OK){
        // Retain the owned COM path if the profile may still need removal.
        if(report.rollback==S_OK){
            error=RegDeleteTreeW(scope,key);
            report.rollback=HRESULT_FROM_WIN32(error);
        }
        if(SUCCEEDED(hr)) return E_UNEXPECTED;
    }
    return hr;
}
HRESULT updateRegistration(bool install,Registration &report,HKEY scope=HKEY_CURRENT_USER){
    HRESULT co=CoInitializeEx(nullptr,COINIT_APARTMENTTHREADED);
    if(FAILED(co) && co!=RPC_E_CHANGED_MODE) return co;
    HRESULT result=registration(install,report,scope);
    if(SUCCEEDED(co)) CoUninitialize();
    return result;
}
} // namespace

extern "C" BOOL WINAPI DllMain(HMODULE handle,DWORD reason,LPVOID){
    if(reason==DLL_PROCESS_ATTACH) module=handle;
    return TRUE;
}
STDAPI DllCanUnloadNow(){return InterlockedCompareExchange(&objects,0,0)==0 ? S_OK : S_FALSE;}
STDAPI DllGetClassObject(REFCLSID id,REFIID iid,void **out){
    if(!out) return E_POINTER;
    *out=nullptr;
    if(id!=cls) return CLASS_E_CLASSNOTAVAILABLE;
    Factory *factory=new(std::nothrow) Factory;
    if(!factory) return E_OUTOFMEMORY;
    HRESULT hr=factory->QueryInterface(iid,out);
    factory->Release();
    return hr;
}
// Optional installer diagnostics. The step is a static label valid while
// the DLL is loaded. No input, file paths or account data are logged.
STDAPI TKeyConfigureProfile(BOOL install,const WCHAR **step,HRESULT *rollback){
    Registration report;
    HRESULT hr=updateRegistration(install!=FALSE,report);
    if(step) *step=hr==S_OK?L"Done":report.step;
    if(rollback) *rollback=report.rollback;
    return hr;
}
STDAPI DllRegisterServer(){return TKeyConfigureProfile(TRUE,nullptr,nullptr);}
STDAPI DllUnregisterServer(){return TKeyConfigureProfile(FALSE,nullptr,nullptr);}

// Explicit installer entry point for an all-users installation. The
// installer owns the protected DLL location and its lifecycle. Never
// escalate or silently switch scope after a per-user registration error.
STDAPI DllInstall(BOOL install,LPCWSTR option){
    if(!option || lstrcmpiW(option,L"machine")) return E_INVALIDARG;
    Registration report;
    return updateRegistration(install!=FALSE,report,HKEY_LOCAL_MACHINE);
}
