#pragma once
#include <chrono>

int equalizerSelfTest() {
    std::ofstream report(fs::path(exeDir())/L"test-equalizer.txt");
    int failed=0;
    auto expect=[&](bool ok,const char* name){report<<(ok?"PASS ":"FAIL ")<<name<<'\n';failed+=!ok;};
    eq::Config c,decoded;
    expect(eq::decode(eq::encode(c),decoded) && c==decoded,"versioned profile round trip");
    bool rejected=true;
    for(const auto& text:std::array<std::string,5>{{"",eq::encode(c)+",1",eq::encode(c)+"\n","2"+eq::encode(c).substr(1),"1,0,1,100,1"}})
        rejected &= !eq::decode(text,decoded);
    auto invalid=c;invalid.bands[0].hz=0;
    rejected &= !eq::decode(eq::encode(invalid),decoded);
    invalid=c;invalid.bands[5].gain=121;
    rejected &= !eq::decode(eq::encode(invalid),decoded);
    expect(rejected && decoded==c,"invalid, truncated and future profiles rejected without mutation");

    eq::Processor processor;
    bool exact=true;
    for(int i=0;i<1000;++i){float l=.1234567f,r=-.2345678f;processor.process(l,r);exact &= l==.1234567f && r==-.2345678f;}
    c.enabled=1;processor.configure(c);
    for(int i=0;i<1000;++i){float l=.1234567f,r=-.2345678f;processor.process(l,r);exact &= l==.1234567f && r==-.2345678f;}
    expect(exact,"bypass and enabled flat are transparent, both channels");

    eq::Band peak{1000,60,100,0};
    auto close=[](double a,double b){return std::abs(a-b)<1e-7;};
    expect(close(20*std::log10(eq::coefficients(peak,100).magnitude(1000)),6),"reference +6 dB peaking response");
    expect(close(20*std::log10(eq::coefficients(peak,50).magnitude(1000)),3),"intensity scales gain in dB");
    peak.kind=1;
    expect(close(20*std::log10(eq::coefficients(peak,100).magnitude(0)),6),"low shelf DC reference");
    peak.kind=2;
    expect(close(20*std::log10(eq::coefficients(peak,100).magnitude(24000)),6),"high shelf Nyquist reference");

    auto sineGain=[&](int gain,bool compensation){
        eq::Config config;config.enabled=1;config.autoGain=compensation;config.bands[5].gain=gain;
        eq::Processor p;p.configure(config);double input=0,output=0;bool silent=true;
        for(int i=0;i<48000;++i){float a=float(.1*std::sin(2*eq::pi*i/48)),b=0;double before=a;p.process(a,b);
            if(i>=24000){input+=before*before;output+=double(a)*a;}silent &= b==0;}
        expect(silent,"stereo filter histories are independent");
        return 10*std::log10(output/input);
    };
    expect(std::abs(sineGain(60,false)-6)<.002,"rendered sine receives +6 dB");
    expect(std::abs(sineGain(-60,false)+6)<.002,"rendered sine receives -6 dB");
    expect(std::abs(sineGain(60,true))<.01,"automatic headroom offsets the curve maximum");

    bool stable=true;
    for(int kind=0;kind<3;++kind)for(int hz:{20,1000,20000})for(int q:{30,1000})for(int gain:{-120,120}) {
        eq::Config extreme;extreme.enabled=1;
        for(auto& b:extreme.bands)b={hz,gain,q,kind};
        eq::Processor p;p.configure(extreme);
        for(int i=0;i<8000;++i){float l=i==0?.1f:0.f,r=-l;p.process(l,r);stable &= std::isfinite(l)&&std::isfinite(r)&&std::abs(l)<4;}
    }
    expect(stable,"extreme valid frequencies/Q/gains stay finite on impulse and silence");

    eq::Processor changing;float previous=0;double maxJump=0;
    bool finite=true;
    for(int i=0;i<48000;++i){
        if(i%240==0){eq::Config target;target.enabled=1;target.bands[5].gain=(i/240)%2?120:-120;changing.configure(target);}
        float l=float(.05*std::sin(2*eq::pi*100*i/48000)),r=-l;changing.process(l,r);
        finite &= std::isfinite(l)&&std::isfinite(r);maxJump=std::max(maxJump,double(std::abs(l-previous)));previous=l;
    }
    expect(finite && maxJump<.01,"rapid edits are crossfaded rather than abruptly switched");

    std::array<eq::Processor,2> channels;
    c=eq::Config{};c.enabled=1;
    for(size_t i=0;i<c.bands.size();++i)c.bands[i].gain=i%2?25:-25;
    auto begin=std::chrono::steady_clock::now();
    for(int i=0;i<20;++i)for(auto& p:channels){c.strength=80+i;p.configure(c);float l=.1f,r=-.1f;for(int n=0;n<480;++n)p.process(l,r);}
    auto setupEnd=std::chrono::steady_clock::now();
    double checksum=0;
    constexpr int count=480000;
    for(int i=0;i<count;++i)for(auto& p:channels){float l=.1f,r=-.1f;p.process(l,r);checksum+=l;}
    auto end=std::chrono::steady_clock::now();
    expect(std::isfinite(checksum),"two independent ten-band channels process without non-finite output");
    report<<"BENCH two-channel EQ: "<<std::chrono::duration<double,std::milli>(end-setupEnd).count()
        <<" ms for 10 seconds of stereo PC + stereo Chat; setup/crossfade batches: "
        <<std::chrono::duration<double,std::milli>(setupEnd-begin).count()<<" ms\n";
    report<<"SUMMARY "<<failed<<" failed\n";return failed?1:0;
}
