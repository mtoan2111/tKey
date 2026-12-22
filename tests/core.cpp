// SPDX-License-Identifier: GPL-2.0-or-later
#include "tkey.h"
#include <cassert>
#include <iostream>
#include <string>
#include <random>
using namespace std;
u16string edit(u16string input, bool address = false, bool secure = false) {
    tk_reset();
    u16string result;
    for (auto c : input) {
        uint16_t buf[TK_CAPACITY];
        int erase;
        int n = tk_key(c, address, secure, &erase, buf);
        if (n == TK_CONSUMED) {
            assert(erase == 0 && c != 8);
            continue;
        }
        assert(n >= 0 && n <= TK_CAPACITY && erase >= 0 && erase <= result.size());
        if (c == 8 && !n) {
            assert(!erase && !n);
            if (!result.empty()) result.pop_back();
        } else if (n) {
            result.resize(result.size()-erase);
            for (int i=0; i<n; ++i) result += buf[i];
        } else result += c;
    }
    return result;
}
// Emulate an address bar which selects an inline suggestion after the first o.
// The first printable key replaces that selection. Backspace normally consumes
// just the selection, which would leave an extra o without tk_sequence.
void addressTest(bool suggested) {
    tk_reset();
    uint16_t out[TK_CAPACITY], events[2*TK_CAPACITY+2];
    int erase = 0;
    assert(tk_key('o',true,false,&erase,out)==0);
    u16string field = suggested ? u"open.example" : u"o";
    int count = tk_key('o',true,false,&erase,out);
    assert(count==1 && erase==1);
    int len = tk_sequence(true,erase,out,count,events);
    for (int i=0;i<len;++i) {
        if (suggested) {
            field.resize(1);
            suggested=false;
            if (events[i]==8) continue;
        }
        if (events[i]==8) { assert(!field.empty()); field.pop_back(); }
        else field+=events[i];
    }
    assert(field==u"ô");
    assert(tk_key(8,true,false,&erase,out)==0 && erase==0);
}

void stress() {
    mt19937 rng(17122026);
    u16string keys=u"aaaaeeioouuyzwddfjsrxgnhtpclkqmbtAOUW[]{}0123456789\b\b\b\b\b\b .ô";
    for (int mode=0;mode<4;++mode) {
        tk_configure(mode&1, mode&2, false);
        for(int i=0;i<5000;++i) {
            u16string phrase;
            for (int j=0;j<80;++j) phrase+=keys[rng()%keys.size()];
            edit(phrase);
        }
    }
}
int main() {
    tk_configure(false, false, true);
    assert(edit(u"w W ww oo ô") == u"ư Ư w ô ô");
    assert(edit(u"[[ ]] [[]] ][ thw ws") == u"[ ] [] ươ thư ứ");
    assert(edit(u"uw ow aw dd") == u"ư ơ ă đ");
    assert(edit(u"Tooi yeeu tieengs Vieetj") == u"Tôi yêu tiếng Việt");
    assert(edit(u"DDUOWNGF") == u"ĐƯỜNG");
    assert(edit(u"hoanf\b") == u"hòa");
    assert(edit(u"oo\b") == u"");
    assert(edit(u"oos\babc") == u"abc");
    assert(edit(u"tieeng\bs") == u"tiến");
    assert(edit(u"khuyeens \bs ddang \bs") == u"khuyến đáng");
    assert(edit(u"www.google.com/oo?x=ô",true) == u"www.google.com/oo?x=ô");
    assert(edit(u"wooss dd oo",false,true) == u"wooss dd oo");
    assert(edit(u"oo oo ô",true) == u"oo oo ô");
    tk_configure(false, true, false);
    addressTest(false);
    addressTest(true);
    assert(edit(u"w W www.tkey.com [[ ]]",true) == u"w W www.tkey.com [ ]");
    assert(edit(u"oo",true) == u"ô");
    assert(edit(u"oo oos oo ow uw",true) == u"ô ố ô ơ ư");
    assert(edit(u"hoaf") == u"hoà");
    tk_configure(true, false, true);
    assert(edit(u"To6i ye6u tie6ng1 Vie6t5") == u"Tôi yêu tiếng Việt");
    assert(tk_address_label("Address and search bar"));
    assert(tk_address_label("Thanh địa chỉ"));
    assert(tk_address_label("WEB_BROWSER_ADDRESS_AND_SEARCH_FIELD"));
    assert(tk_address_label("Search Google or type a URL"));
    assert(tk_address_label("Tìm kiếm trên Google hoặc nhập một URL"));
    assert(!tk_address_label("Search messages"));
    stress();
    cout << "Core tests passed\n";
}
