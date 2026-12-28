// Max v8.codebox. One cached ARGB frame. live.push requests changes on bang.
inlets = 1; outlets = 1;
var frame = null, pixels = null, dirty = true, busy = false, enabled = false, last = -Infinity;
var requested = -Infinity;
var focus = "", path = "ABCDEF", letters = path, values = Object.assign({}, INITIAL);
var names = ["DRIVE","LOW PASS","CHORUS","ECHO","ROOM","PULSE","WIDTH","COMP","CRUSH"];
var paints = [0xff973f,0xb0bf73,0x64b7fa,0x43dcb5,0xefdfbe,0xf9cd49,0xd49def,0xacbacd,0xff736c];
var ink = 0x0d1319, dim = 0x34404c, white = 0xf3f5ef, silver = 0xaeb8bf;
var glyphs = {
    A:[14,17,17,31,17,17,17],B:[30,17,17,30,17,17,30],C:[15,16,16,16,16,16,15],
    D:[30,17,17,17,17,17,30],E:[31,16,16,30,16,16,31],F:[31,16,16,30,16,16,16],
    G:[15,16,16,23,17,17,15],H:[17,17,17,31,17,17,17],I:[31,4,4,4,4,4,31],
    J:[7,2,2,2,2,18,12],K:[17,18,20,24,20,18,17],L:[16,16,16,16,16,16,31],
    M:[17,27,21,21,17,17,17],N:[17,17,25,21,19,17,17],O:[14,17,17,17,17,17,14],
    P:[30,17,17,30,16,16,16],Q:[14,17,17,17,21,18,13],R:[30,17,17,30,20,18,17],
    S:[15,16,16,14,1,1,30],T:[31,4,4,4,4,4,4],U:[17,17,17,17,17,17,14],
    V:[17,17,17,17,17,10,4],W:[17,17,17,21,21,21,10],X:[17,17,10,4,10,17,17],
    Y:[17,17,10,4,4,4,4],Z:[31,1,2,4,8,16,31],
    0:[14,17,19,21,25,17,14],1:[4,12,4,4,4,4,14],2:[14,17,1,2,4,8,31],
    3:[30,1,1,14,1,1,30],4:[2,6,10,18,31,2,2],5:[31,16,16,30,1,1,30],
    6:[14,16,16,30,17,17,14],7:[31,1,2,4,8,8,8],8:[14,17,17,14,17,17,14],
    9:[14,17,17,15,1,1,14],"%":[17,2,2,4,8,8,17],"-":[0,0,0,31,0,0,0],
    ".":[0,0,0,0,0,6,6],">":[0,8,4,2,4,8,0]
};
function rect(x,y,w,h,c) {
    var data=pixels;
    for (var j=y; j<y+h; j++) {
        var offset=(j*960+x)*4;
        for (var i=0; i<w; i++) {
            data[offset++]=255; data[offset++]=c>>16;
            data[offset++]=c>>8; data[offset++]=c;
        }
    }
}
function text(x,y,t,c,s) {
    for (var k=0; k<t.length; k++, x+=6*s) {
        var ch=glyphs[t[k]];
        if (ch) for (var j=0; j<7; j++) for (var i=0; i<5; i++)
            if (ch[j] & (16>>i)) rect(x+i*s,y+j*s,s,s,c);
    }
}
function circle(x,y,r,c) {
    for (var i=-r; i<=r; i++) {
        var d=Math.round(Math.sqrt(r*r-i*i));
        rect(x-d,y+i,2*d+1,1,c);
    }
}
function draw() {
    var i, x, c, k, tint;
    rect(0,0,960,160,ink);
    text(9,4,"OPENATA    FX STACK    >    SIGNAL ORDER",silver,1);
    text(736,4,"MAIN ENCODERS STAY IN LETTER ORDER",silver,1);
    for (i=0;i<6;i++) {
        x=160*i+5; c=path[i]; k=c.toLowerCase()+"_";
        var on=values[k+"on"], kind=values[k+"effect"];
        tint=paints[kind];
        if (focus===c) rect(x-3,13,156,84,white);
        rect(x,16,150,78,on?tint:dim);
        rect(x+5,20,23,21,ink);
        text(x+12,24,c,on?tint:white,2);
        text(x+35,24,names[kind],on?ink:white,2);
        rect(x+4,44,142,46,0x1c242b);
        for (var j=0;j<3;j++) {
            var cx=x+22+j*37, p=values[k+["x","y","mix"][j]], a=(p-.5)*4.6;
            circle(cx,62,13,on?tint:dim);
            circle(cx,62,11,ink);
            for (var r=3;r<=10;r++)
                rect(cx+Math.round(r*Math.sin(a))-1,61-Math.round(r*Math.cos(a)),3,3,white);
            text(cx-(j===2?8:2),79,["1","2","WET"][j],silver,1);
        }
        circle(x+127,61,6,on?tint:dim);
        text(x+(on?122:119),79,on?"ON":"OFF",white,1);
    }
    for (i=0;i<8;i++) {
        x=120*i+7; c=letters[i];
        k=c?c.toLowerCase()+"_mix":i===6?"stack_mix":"output";
        var v=values[k], amount=i===7?(v+36)/42:v;
        tint=c?paints[values[c.toLowerCase()+"_effect"]]:white;
        rect(x,102,106,52,0x1c242b);
        rect(x,102,106,4,dim);
        rect(x,102,Math.round(106*amount),4,tint);
        var label=c?"WET "+c:i===6?"MIX":"OUTPUT";
        var val=i===7?v.toFixed(1)+" DB":Math.round(100*v)+"%";
        text(x+54-label.length*6,112,label,tint,2);
        text(x+54-val.length*6,134,val,white,2);
    }
}
function param(id,v) {
    if (!Object.prototype.hasOwnProperty.call(values,id) || !Number.isFinite(v) || v===values[id]) return;
    if (id==="order") {
        var n=Math.max(0,Math.min(719,Math.round(v))), rest=letters.split("");
        path="";
        for (var d of [120,24,6,2,1,1]) { path+=rest.splice(Math.floor(n/d),1)[0]; n%=d; }
    } else {
        if (id.endsWith("_effect")) v=Math.max(0,Math.min(8,Math.round(v)));
        else if (id==="output") v=Math.max(-36,Math.min(6,v));
        else v=Math.max(0,Math.min(1,v));
        focus=id[1]==="_"?id[0].toUpperCase():"";
    }
    values[id]=v;
    dirty=true;
}
function screen(v) {
    enabled=Boolean(v);
    last=-Infinity;
    dirty=true;
    outlet(0,"display",enabled?1:0);
    if (enabled) { bang(); requested=-Infinity; }
}
function bang() {
    if (!enabled || busy) return;
    var now=Date.now();
    // On the first request or after a gap (device selection, reconnect),
    // supply the cached name once. No repaint or matrix copy while unchanged.
    var refresh=now-requested>1000;
    requested=now;
    if (!dirty) {
        if (refresh && frame) {
            busy=true;
            try { outlet(0,"jit_matrix",frame.name); } finally { busy=false; }
        }
        return;
    }
    if (now>=last && now-last<67) return;
    busy=true;
    try {
        if (!frame) {
            frame=new JitterMatrix(4,"char",960,160);
            pixels=new Uint8Array(960*160*4);
        }
        draw();
        frame.copyarraytomatrix(pixels);
        dirty=false;
        last=now;
        outlet(0,"jit_matrix",frame.name);
    } catch (e) {
        enabled=false;
        outlet(0,"display",0);
        error("Openata Push display disabled. "+String(e)+"\n");
    } finally { busy=false; }
}
function notifydeleted() { enabled=false; frame=null; pixels=null; }
