#pragma once
#include <array>
#include <algorithm>
#include <charconv>
#include <cmath>
#include <string>
#include <sstream>

// Device-independent DSP. No Windows, HID, UI, allocations or locks in process().
namespace eq {
constexpr double rate = 48000, pi = 3.14159265358979323846;
struct Band {
    int hz = 1000, gain = 0, q = 100, kind = 0; // gain: 0.1 dB, Q: 0.01; peak/low shelf/high shelf
    bool operator==(const Band& b) const { return hz==b.hz && gain==b.gain && q==b.q && kind==b.kind; }
};
struct Config {
    int enabled = 0, preset = 1, strength = 100, autoGain = 1;
    std::array<Band, 10> bands{{{31,0,100,0},{62,0,100,0},{125,0,100,0},
        {250,0,100,0},{500,0,100,0},{1000,0,100,0},{2000,0,100,0},
        {4000,0,100,0},{8000,0,100,0},{16000,0,100,0}}};
    bool valid() const {
        if ((enabled!=0 && enabled!=1) || preset<0 || preset>8 || strength<0 || strength>100 ||
            (autoGain!=0 && autoGain!=1)) return false;
        for (const auto& b:bands) if (b.hz<20 || b.hz>20000 || b.gain<-120 || b.gain>120 ||
            b.q<30 || b.q>1000 || b.kind<0 || b.kind>2) return false;
        return true;
    }
    bool operator==(const Config& b) const {
        return enabled==b.enabled && preset==b.preset && strength==b.strength &&
            autoGain==b.autoGain && bands==b.bands;
    }
    bool operator!=(const Config& b) const { return !(*this==b); }
};

// Versioned, bounded integer-only wire/storage format; replace an entire channel atomically.
inline std::string encode(const Config& c) {
    std::ostringstream s;
    s<<1<<','<<c.enabled<<','<<c.preset<<','<<c.strength<<','<<c.autoGain;
    for (const auto& b:c.bands) s<<','<<b.hz<<','<<b.gain<<','<<b.q<<','<<b.kind;
    return s.str();
}
inline bool decode(const std::string& text, Config& output) {
    if (text.empty() || text.size()>768) return false;
    std::array<int,45> values{};
    const char* p=text.data(); const char* end=p+text.size();
    for (size_t i=0;i<values.size();++i) {
        const char* stop=std::find(p,end,',');
        auto result=std::from_chars(p,stop,values[i]);
        if (p==stop || result.ec!=std::errc() || result.ptr!=stop ||
            (i+1<values.size() ? stop==end : stop!=end)) return false;
        p=stop==end ? end : stop+1;
    }
    if (values[0]!=1) return false;
    Config c; c.enabled=values[1];c.preset=values[2];c.strength=values[3];c.autoGain=values[4];
    for(size_t i=0;i<c.bands.size();++i) {
        size_t n=5+4*i;c.bands[i]={values[n],values[n+1],values[n+2],values[n+3]};
    }
    if (!c.valid()) return false;
    output=c;return true;
}
inline void json(std::ostream& s,const Config& c) {
    s<<"{\"enabled\":"<<c.enabled<<",\"preset\":"<<c.preset<<",\"strength\":"<<c.strength
        <<",\"autoGain\":"<<c.autoGain<<",\"bands\":[";
    for(size_t i=0;i<c.bands.size();++i) {
        const auto& b=c.bands[i];if(i)s<<',';
        s<<"{\"hz\":"<<b.hz<<",\"gain\":"<<b.gain<<",\"q\":"<<b.q<<",\"kind\":"<<b.kind<<'}';
    }
    s<<"]}";
}

struct Coefficients {
    double b0=1,b1=0,b2=0,a1=0,a2=0;
    double magnitude(double hz) const {
        double w=2*pi*hz/rate,c=std::cos(w),s=std::sin(w),c2=std::cos(2*w),s2=std::sin(2*w);
        double nr=b0+b1*c+b2*c2,ni=-b1*s-b2*s2,dr=1+a1*c+a2*c2,di=-a1*s-a2*s2;
        return std::sqrt((nr*nr+ni*ni)/std::max(1e-30,dr*dr+di*di));
    }
};
// RBJ biquad equations, independently implemented from the W3C Audio EQ Cookbook.
inline Coefficients coefficients(const Band& b,int strength) {
    if (b.gain==0 || strength==0) return {};
    const double a=std::pow(10.0,double(b.gain)*strength/40000.0);
    const double w=2*pi*b.hz/rate,c=std::cos(w),alpha=std::sin(w)/(2*(b.q/100.0));
    double b0,b1,b2,a0,a1,a2;
    if (b.kind==0) {
        b0=1+alpha*a;b1=-2*c;b2=1-alpha*a;
        a0=1+alpha/a;a1=-2*c;a2=1-alpha/a;
    } else {
        // Shelves use the standard monotonic slope S=1 (Q applies to peaking bands).
        const double k=std::sin(w)*std::sqrt(2*a);
        if (b.kind==1) {
            b0=a*((a+1)-(a-1)*c+k);b1=2*a*((a-1)-(a+1)*c);b2=a*((a+1)-(a-1)*c-k);
            a0=(a+1)+(a-1)*c+k;a1=-2*((a-1)+(a+1)*c);a2=(a+1)+(a-1)*c-k;
        } else {
            b0=a*((a+1)+(a-1)*c+k);b1=-2*a*((a-1)+(a+1)*c);b2=a*((a+1)+(a-1)*c-k);
            a0=(a+1)-(a-1)*c+k;a1=2*((a-1)-(a+1)*c);a2=(a+1)-(a-1)*c-k;
        }
    }
    return {b0/a0,b1/a0,b2/a0,a1/a0,a2/a0};
}

class Chain {
    struct Filter {
        Coefficients c;
        std::array<double,2> z1{},z2{};
        double next(double x,size_t channel) {
            double y=c.b0*x+z1[channel];
            z1[channel]=c.b1*x-c.a1*y+z2[channel];z2[channel]=c.b2*x-c.a2*y;
            if(std::abs(z1[channel])<1e-24)z1[channel]=0;
            if(std::abs(z2[channel])<1e-24)z2[channel]=0;
            return y;
        }
    };
    std::array<Filter,10> filters{};
    double preamp=1;
    bool bypass=true;
public:
    void configure(const Config& config) {
        *this=Chain{};
        bypass=!config.enabled || config.strength==0;
        if(bypass)return;
        bypass=true;
        for(size_t i=0;i<filters.size();++i) {
            filters[i].c=coefficients(config.bands[i],config.strength);
            bypass &= config.bands[i].gain==0;
        }
        if(config.autoGain && !bypass) {
            double maximum=1;
            auto measure=[&](double hz) {
                double value=1;for(const auto& f:filters)value*=f.c.magnitude(hz);
                maximum=std::max(maximum,value);
            };
            // Include DC, Nyquist and exact band centres as well as a logarithmic grid.
            measure(0);measure(rate/2);
            for(int i=0;i<=512;++i)measure(20*std::pow(1000.0,i/512.0));
            for(const auto& b:config.bands)measure(b.hz);
            preamp=1/maximum;
        }
    }
    std::array<double,2> next(float left,float right) {
        std::array<double,2> result{{left,right}};
        if(bypass)return result;
        for(size_t ch=0;ch<2;++ch) {
            result[ch]*=preamp;
            for(auto& f:filters)result[ch]=f.next(result[ch],ch);
            if(!std::isfinite(result[ch]))result[ch]=0;
        }
        return result;
    }
};

class Processor {
    Config current,requested;
    Chain active,incoming;
    unsigned remaining=0;
    static constexpr unsigned transition=480; // 10 ms crossfade, no added buffering.
public:
    void configure(const Config& c) {
        if(!c.valid())return;
        requested=c;
        if(remaining || current==requested)return;
        incoming.configure(requested);current=requested;remaining=transition;
    }
    void process(float& left,float& right) {
        auto a=active.next(left,right);
        if(remaining) {
            auto b=incoming.next(left,right);
            double blend=double(transition-remaining+1)/transition;
            for(size_t ch=0;ch<2;++ch)a[ch]+=(b[ch]-a[ch])*blend;
            if(--remaining==0)active=incoming;
        }
        left=float(a[0]);right=float(a[1]);
    }
};
}
