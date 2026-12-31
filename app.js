// DT04 and AUTO11 snapshot. Each measurement holds complete bytes, encode and decode
// MB/s, then peak encode and decode RSS in KiB. Null means unmeasured.
const rows = [
  ["ZPAQ max6", [142252605,.296,.267,15713704,14737360], [714518,.049,.051,11053592,11054020], "M2g"],
  ["TAK", [161021442,0.721,1.316,938172,827828], [660063,0.203,0.208,217660,216764]],
  ["Kanzi TPAQX", [161713452,1.909,1.874,3375976,3016728], [731722,.078,.085,1205196,1203772], "M2f"],
  ["libbsc", [164205798,7.518,15.783,4666372,4614032], [805814,10.010,10.289,11904,11904], "M2e"],
  ["ZPAQ method 5", [168590741,.293,.289,1022136,944152], [718255,.326,.336,92972,92868], "M2d"],
  ["lrzip + ZPAQ", [169690184,.435,.428,1964216,991824], [730326,.211,.241,230068,227908], "M2c"],
  ["bzip3", [169990721,7.041,5.232,3183232,3183668], [802791,.108,.095,2138240,2138160], "M2b"],
  ["7-Zip PPMd", [178828757,2.819,2.686,1674540,1673548], [782131,5.835,5.953,17768,17068], "M2a"],
  ["xz -9e · 512 MiB", [199435536,.599,65.744,5483648,525184], null],
  ["xz -9", [213370900,.713,50.546,690176,66432], [885716,1.836,40.260,61056,9088]],
  ["Zstandard -19", [235328939,.895,181.521,234496,12160], [921073]],
  ["gzip -9", [322591988,13.143,98.005,9216,9216], [1059335]],
];
const tak = rows.find(row=>row[0]==="TAK"), raw = [0,1000000000,3251493];
const $ = s => document.querySelector(s);
const fmt = n => n.toLocaleString("en-US");
let dataset = 1, metric = 0, table = false;
const speed = n => n == null ? "—" : n.toFixed(3);
const size = n => dataset === 1 ? (n/1e6).toFixed(2)+" MB" : (n/1e3).toFixed(2)+" kB";
const value = r => metric === 3 ? (r[3] == null ? null : Math.max(r[3],r[4])/1024) : r[metric];
const units = n => [size(n),speed(n)+" MB/s",speed(n)+" MB/s",n.toFixed(1)+" MiB"][metric];
const html = (tag, text) => "<"+tag+">"+text+"</"+tag+">";
function render(){
  renderHistory();
  const data = rows.filter(r=>r[dataset]);
  const ranked = data.filter(r=>value(r[dataset])!=null)
    .sort((a,b)=>(value(a[dataset])-value(b[dataset]))*([1,-1,-1,1][metric]));
  const [bytes,enc,dec,,ram] = tak[dataset];
  tak[0] = dataset===1 ? "TAK DT04" : "TAK AUTO11";
  $("#input").textContent = dataset===1 ? "1 GB · 1 file" : "3.25 MB · 18 files";
  $(".metrics").innerHTML = [
    ["TAK size",size(bytes)],["Encode speed",speed(enc)+" MB/s"],
    ["Decode speed",speed(dec)+" MB/s"],["Decoder RAM",(ram/1024).toFixed(1)+" MiB"]
  ].map(([label,v])=>'<div><span>'+label+'</span><strong>'+v.replace(" "," <small>")+'</small></strong></div>').join("");
  $("#direction").textContent = metric===0?"↓ Smaller is better":metric===3?"↓ Lower is better":"↑ Faster is better";
  const missing = data.length-ranked.length;
  $("#note").textContent = [
    "Complete files, including headers and metadata. Raw input "+fmt(raw[dataset])+" bytes. TAK saves "+((1-bytes/raw[dataset])*100).toFixed(2)+"%.",
    "Original megabytes encoded per second. Hosts and memory limits vary.",
    "Original megabytes decoded per second. External byte comparison is outside TAK timing.",
    "Highest peak process memory during encoding or decoding. Temporary storage excluded."
  ][metric]+(dataset===1?" DT04 rates use end-to-end timings.":"")+(missing?" "+missing+" compressors lack this measurement.":"");
  const bars=$("#bars"), grid=$("#grid");
  if ($("#plot") && window.Plotly) Plotly.purge($("#plot"));
  bars.innerHTML="";
  bars.hidden=table;
  grid.hidden=!table;
  if (table) {
    const ordered=ranked.concat(data.filter(r=>value(r[dataset])==null));
    grid.innerHTML='<table><thead><tr>'+["Compressor","Bytes","Encode MB/s","Decode MB/s","Encode KiB","Decode KiB"].map(x=>html("th",x)).join("")+'</tr></thead><tbody>'+
      ordered.map(r=>{
        const [n,e,d,m,p]=r[dataset];
        return '<tr class="'+(r===tak?"current":"")+'">'+[r[0],fmt(n),speed(e),speed(d),m?fmt(m):"—",p?fmt(p):"—"].map(x=>html("td",x)).join("")+'</tr>';
      }).join("")+'<tr><td>Raw input</td><td>'+fmt(raw[dataset])+'</td><td colspan="4"></td></tr></tbody></table>';
    grid.scrollLeft=0;
    return;
  }
  bars.innerHTML=ranked.map(r=>'<div class="bar '+(r===tak?"current":"")+'"><span>'+r[0]+'</span><strong>'+units(value(r[dataset]))+'</strong></div>').join("")+'<div id="plot" aria-hidden="true"></div>';
  const values=ranked.map(r=>value(r[dataset]));
  if(!window.Plotly) {
    // Keep comparisons usable if an external script is unavailable.
    $("#plot").innerHTML=ranked.map((r,i)=>{
      const w=100*values[i]/(Math.max(...values)*1.01);
      const color=r===tak?colors().accent:colors().bar;
      return '<div class="fallback" title="'+(metric===0?fmt(values[i])+" bytes":units(values[i]))+'"><div style="width:'+w+'%;background:'+color+'"></div></div>';
    }).join("");
    return;
  }
  Plotly.newPlot("plot",[{
    type:"bar",orientation:"h",x:values,y:ranked.map((_,i)=>i),
    marker:{color:ranked.map(r=>r===tak?colors().accent:colors().bar),cornerradius:4},
    text:ranked.map(r=>r[0]+"<br>"+(metric===0?fmt(r[dataset][0])+" bytes":units(value(r[dataset])))),
    textposition:"none",hovertemplate:"%{text}<extra></extra>"
  }],{
    margin:{t:0,b:0,l:0,r:0},bargap:.55,showlegend:false,dragmode:false,
    paper_bgcolor:"transparent",plot_bgcolor:"transparent",
    xaxis:{range:[0,Math.max(...values)*1.01],showticklabels:false,gridcolor:"#e5ebf055",zeroline:false,fixedrange:true},
    yaxis:{visible:false,range:[ranked.length-.5,-.5],fixedrange:true},
    hoverlabel:{bgcolor:"#112239",font:{color:"white",family:"Inter, Arial"}}
  },{responsive:true,displayModeBar:false,scrollZoom:false});
}
function controls(selector,update){
  const buttons=[...document.querySelectorAll(selector+" button")];
  buttons.forEach((b,i)=>b.onclick=()=>{
    buttons.forEach(x=>x.setAttribute("aria-pressed",String(x===b)));
    const anchor=b.closest("#history");
    const top=anchor?.getBoundingClientRect().top;
    update(i);render();
    if(anchor) window.scrollBy({top:anchor.getBoundingClientRect().top-top,behavior:"instant"});
  });
}
controls(".dataset",i=>dataset=i+1);
controls(".views",i=>table=!!i);
controls(".toolbar .tabs:not(.corpus)",i=>metric=i);
const position = mb => 100*(322-mb)/(322-89)+"%";
const mark = position(tak[1][0]/1e6);
$("#track").style.setProperty("--progress",mark);
const milestones=["Smaller than gzip","Smaller than xz","Lower storage costs","Specialist compression","Leading compressors"];
$("#track").innerHTML=[322,197,130,107.5,89].map((n,i)=>
  '<div title="'+milestones[i]+'" class="tick '+(i<2?"done":"")+'" style="left:'+position(n)+'"><b>M'+(i+1)+'</b><br>'+(i===3?"105–110":n)+' MB</div>').join("")+
  '<b class="pin" style="left:'+mark+'">TAK '+(tak[1][0]/1e6).toFixed(2)+' MB</b>';
const max6 = rows.find(row=>row[3]==="M2g");
$("#gap").textContent=fmt(tak[1][0]-max6[1][0]+1);
$("#margin").textContent=fmt(max6[2][0]-tak[2][0]);
$("#steps").innerHTML=rows.filter(r=>r[3]).sort((a,b)=>a[3].localeCompare(b[3])).map(r=>
  "<p><b>"+r[3]+"</b>"+r[0]+"<span>"+(!r[1]?"Unmeasured":r[1][0]>tak[1][0]&&r[2][0]>tak[2][0]?"Reached":"Pending")+"</span></p>").join("");
$("#links").innerHTML=Object.entries({
  "Calgary TAK":"research/experiments/2026-12-17-lags.md",
  "enwik9 TAK":"research/experiments/2026-12-31-interactions.md",
  "ZPAQ max6":"benchmarks/reports/2026-12-14-max6.md",
  "Competitor runs":"benchmarks/reports/2026-12-03-general-purpose-checkpoints.md",
  "xz settings":"research/experiments/2026-12-01-enwik9-xz-references.md",
  "Calgary xz":"research/experiments/2026-11-30-raster-column-scan.md",
  "Zstandard":"research/experiments/2026-11-30-tk32-word-dictionary.md",
  "gzip":"benchmarks/reports/raw/2026-11-22-enwik9-external.tsv",
  "Raw records":"benchmarks/reports/raw",
  "Protocol":"benchmarks/methodology/phase-1.md"
}).map(([label,path])=>'<a href="https://github.com/403-html/tak/'+(path.endsWith("raw")?"tree":"blob")+'/main/'+path+'">'+label+'</a>').join("");
function terrain(){
  const c=$("canvas"),ctx=c.getContext("2d"),ratio=Math.min(devicePixelRatio,2);
  c.width=c.clientWidth*ratio;c.height=c.clientHeight*ratio;
  ctx.scale(c.width/760,c.height/250);
  const gradient=ctx.createLinearGradient(80,0,750,0);
  gradient.addColorStop(0,"#457ac0");gradient.addColorStop(.52,"#33dcc0");gradient.addColorStop(1,"#59adff");
  ctx.strokeStyle=gradient;ctx.lineWidth=.9;
  for(let i=0;i<56;i++){
    const t=i/55;
    ctx.beginPath();
    for(let x=0;x<=760;x+=3){
      const peak=(p,w)=>Math.exp(-(((x-p)/w)**2));
      const y=156+100*t-133*peak(406+163*t,90+65*t)-70*peak(688-78*t,73)-41*peak(211+36*t,92)+15*Math.sin(x/48+t*5);
      ctx.lineTo(x,y);
    }
    ctx.globalAlpha=.78-t*.48;ctx.stroke();
  }
}
window.addEventListener("resize",terrain);
window.addEventListener("DOMContentLoaded",()=>{terrain();render()});

// Complete artifact sizes only. A null means no new verified record.
// The filename doubles as the evidence link and the RFC identifier.
const records = [
  ["0006-finite-strength-context-prior", "Context prior", 368643002, 1107385],
  ["0009-bounded-exact-match-control", "Exact matches", 315578766, 1029480],
  ["0014-entropy-coded-lz-gate", "Entropy-coded LZ", 281430633, 1004678],
  ["0015-two-candidate-lz-opportunity", "Two LZ candidates", 276339048, 996359],
  ["0016-price-based-lz-parser", "Price-based parsing", 251978489, 950768],
  ["0017-literal-phase-match-reliability", "Literal phase", 251698380, 947716],
  ["0019-structural-lz-block-types", "Structural blocks", 249762881, 942454],
  ["0032-bounded-variable-order", "Variable order", 246642016, 918436],
  ["0034-tk32-literal-repricing", "Literal repricing", 243396020, 906449],
  ["0038-byte-shuffle", "Byte shuffle", null, 893989],
  ["0050-cumulative-tk32-selection", "Parser selection", 240235687, 890567],
  ["0053-combined-tk32-selection", "Match search", 239462967, 888446],
  ["0054-raster-column-scan", "Column scan", null, 873045],
  ["0055-wider-match-chain", "Wider match chain", 237012080, null],
  ["0079-tk32-word-dictionary-selection", "Word dictionary", 232193874, null],
  ["0083-twd3-short-word-selection", "Short word codes", 231040611, null],
  ["0087-twd6-adaptive-palette", "Adaptive palette", 230058862, null],
  ["0091-twd7-larger-training-budget", "Larger training set", 229777399, null],
  ["0095-banked-word-dictionary", "Dictionary banks", 218903962, null],
  ["0096-twd9-dictionary-capacity", "More dictionary banks", 215553087, null],
  ["0097-twd9-dictionary-amortization", "Dictionary amortization", 212697919, null],
  ["0101-adaptive-bwt-runs", "Adaptive BWT runs", 202605093, 847314],
  ["0103-bwt-front-conditioned-ranks", "Front-conditioned ranks", 201712477, 845335],
  ["0104-bwt-larger-blocks", "Larger sort blocks", 196977201, null],
  ["0109-online-tensor-weight", "Online tensor weights", 195474552, 844620],
  ["0111-class-factored-rank-choice", "Rank choice", 191410112, null],
  ["0112-recurrent-run-length-tensor", "Recurrent run lengths", 190823588, 831548],
  ["0113-latent-calibration-chain", "Calibration chain", 190626047, 827892],
  ["0114-rank-context-switching", "Context switching", 188861292, 822453],
  ["0115-context-support-chains", "Adaptive control TKA5", 188807134, null],
  ["0119-contextual-frequency-calibration", "Frequency calibration", 188450414, 821146],
  ["0125-run-length-site-artifacts", "Run-length context", 188436246, null],
  ["0131-local-alphabet-artifacts", "Local alphabets", 184331563, 809309],
  ["0135-timescale-streams", "Two timescales", 183584938, 806304],
  ["0139-alphabet-trust-stream", "Alphabet trust", 182632197, null],
  ["0143-short-alphabet-discount-stream", "Short-history discount", 182570705, null],
  ["0145-exact-length-stream", "Exact length cache", 182505693, 803918],
  ["0147-joint-alphabet-stream", "Joint alphabet states", 182483911, null],
  ["0149-pooled-regime-stream", "Pooled regimes", 182010864, null],
  ["0154-successor-gate-stream", "Successor gate", 181705407, null],
  ["0156-extended-transition-stream", "Longer transitions", 181121937, 797189],
  ["0157-run-mixing", "Run mixing", 179397064, null],
  ["0158-row-contexts", "Raster contexts", null, 777579],
  ["0159-sort-extent", "Wider sort", 175380010, null],
  ["0162-wide-neighborhoods", "Compact inverse sort", 168732554, null],
  ["0163-prefix-experts", "Prefix experts", null, 677023],
  ["0169-rank-boundaries", "Rank boundaries", 168543534, null],
  ["0170-global-sort", "Global suffix sort", 163366700, null],
  ["0171-rank-mass", "Rank interval evidence", 161967067, null],
  ["0174-predictor-switch", "Predictor switching", 161628789, null],
  ["0180-wrap-prediction", "Line wrap prediction", null, 671409],
  ["0195-folded-fields", "Field and phrase boundaries", null, 664123],
  ["0244-cold-start", "Interleaved byte histories", null, 660063],
  ["0288-backfill", "Reversible token dictionary", 161425272, null],
  ["0321-full-neighborhood", "Four-symbol neighborhood", 161320176, null],
  ["0334-byte-decoder", "Local counts and expert memory", 161189451, null],
  ["0360-persistent-copy", "Persistent rank and length prediction", 161154235, null],
  ["0391-full-threebank", "Larger three-run history", 161153560, null],
  ["0394-full-calibration", "Copy probability calibration", 161152018, null],
  ["0398-full-bins", "Decision probability bins", 161071045, null],
  ["0403-full-runs", "Run history calibration", 161029545, null],
  ["0407-full-interactions", "Run history and confidence", 161021442, null],
];
let expanded=false;
const palette=$("#palette");
try {palette.value=localStorage.getItem("tak-colors")==="contrast"?"contrast":"standard"} catch {}
function colors(){
  return palette.value==="contrast"
    ? {accent:"#1352b8",bar:"#7b8490",line:"#364e79"}
    : {accent:"#00836b",bar:"#91a7c3",line:"#597895"};
}
function setPalette(){
  document.body.classList.toggle("contrast",palette.value==="contrast");
  try {localStorage.setItem("tak-colors",palette.value)} catch {}
}
setPalette();
palette.onchange=()=>{setPalette();render()};
controls(".range",i=>expanded=!!i);
controls(".corpus",i=>dataset=i+1);

function renderHistory(){
  for(const name of [".corpus",".dataset"]){
    document.querySelectorAll(name+" button").forEach((b,i)=>b.setAttribute("aria-pressed",String(i+1===dataset)));
  }
  // Start at the measured order-2 controls for RFC 0006.
  let previous=dataset===1?371890796:1473959;
  const wins=[];
  for(const record of records){
    const [slug,label]=record, bytes=record[dataset+1];
    if(bytes==null || bytes>=previous) continue;
    wins.push({slug,label,bytes,saved:previous-bytes});
    previous=bytes;
  }
  const visible=expanded?wins:wins.slice(-8);
  $("#count").textContent=visible.length+" of "+wins.length+" improvements";
  $("#scope").textContent="Bytes saved are measured against the previous record, starting with the order-2 baseline. "+
    (dataset===1?"Only full enwik9 files count."+(expanded?" RFC 0115 shows the winning TKA5 control, excluding TKH5.":""):"Calgary sums 18 files. For pooled results, the last contributing RFC gets credit for the smallest verified combination.")+
    " Select an RFC for methods and costs.";
  const box=$("#timeline");

  box.innerHTML='<div class="history-head"><span>RFC</span><span>Bytes</span><span>Saved</span></div>'+
    visible.map(({slug,label,bytes,saved},i)=>
      '<a class="record '+(i===visible.length-1?"latest":"")+'" href="https://github.com/403-html/tak/blob/main/docs/rfcs/'+slug+'.md" title="'+label+'">'+
      '<span><b>'+slug.slice(0,4)+'</b><span class="topic">'+label+'</span></span>'+
      '<span>'+fmt(bytes)+'</span><span class="saving">'+fmt(saved)+'</span></a>'
    ).join("");
  const best=visible.at(-1);
  $("#best").innerHTML='<a href="'+box.lastElementChild.href+'">RFC '+best.slug.slice(0,4)+' · '+best.label+'</a>'+
    '<span><b>'+fmt(best.bytes)+' bytes</b> · '+fmt(best.saved)+' saved</span>';

  const trend=$("#trend");
  const c=colors();
  const ids=visible.map(r=>r.slug.slice(0,4));
  const y=visible.map(r=>r.bytes);
  const last=y.length-1;
  const unit=dataset===1?1e6:1e3;
  const step=[0.1,0.2,0.5,1,2,5,10,20,30,40,50,100,150].find(n=>n*unit*5>=y[0]-y[last])*unit;
  const pad=(y[0]-y[last])*.08;
  const bottom=y[last]-pad, top=y[0]+pad;
  const ticks=[];
  for(let n=Math.ceil(bottom/step)*step;n<=top;n+=step)ticks.push(n);
  const labels=ticks.map(n=>n/unit+(dataset===1?" MB":" kB"));
  // Space successful RFCs equally. Thin only the labels on narrow screens.
  const margin={l:62,r:20,b:30,t:8};
  const w=trend.clientWidth-margin.l-margin.r;
  const h=trend.clientHeight-margin.t-margin.b;
  const intervals=Math.min(last,Math.max(1,Math.floor(w/46)));
  const indices=Array.from({length:intervals+1},(_,i)=>Math.round(i*last/intervals));
  const font={size:12,color:"#52657b",family:"Inter, Arial"};
  if(window.Plotly){
    Plotly.react(trend,[{
      type:"scatter",mode:"lines+markers",x:ids,y,cliponaxis:false,
      customdata:visible.map(r=>[r.label,fmt(r.saved),fmt(r.bytes),r.slug.slice(0,4)]),
      hovertemplate:"RFC %{customdata[3]} · %{customdata[0]}<br>%{customdata[2]} bytes<br>%{customdata[1]} saved<extra></extra>",
      line:{color:c.line,width:2.5,simplify:false},
      marker:{symbol:ids.map((_,i)=>i===last?"diamond":"circle"),
        color:ids.map((_,i)=>i===last?c.accent:c.line),
        size:ids.map((_,i)=>i===last?14:expanded?7:10),line:{color:"white",width:1.5}}
    }],{
      margin,width:trend.clientWidth,height:trend.clientHeight,
      paper_bgcolor:"transparent",plot_bgcolor:"transparent",showlegend:false,
      xaxis:{type:"category",range:[0,last],tickvals:indices,ticktext:indices.map(i=>ids[i]),
        showgrid:false,tickfont:font,fixedrange:true,tickangle:0},
      yaxis:{range:[bottom,top],tickvals:ticks,ticktext:labels,gridcolor:"#d5dfe6",tickfont:font,fixedrange:true},
      hovermode:"x",hoverlabel:{bgcolor:"#112239",font:{color:"white",size:12}}
    },{displayModeBar:false});
  }else{
    const px=i=>margin.l+w*i/last;
    const py=v=>margin.t+h*(top-v)/(top-bottom);
    const pts=y.map((v,i)=>[px(i),py(v)]);
    trend.innerHTML='<svg width="100%" height="100%" fill="#52657b" font-size="12">'+ticks.map((v,i)=>
      '<path stroke="#d5dfe6" d="M'+margin.l+' '+py(v)+'h'+w+'"/><text x="54" y="'+(py(v)+4)+'" text-anchor="end">'+labels[i]+'</text>').join("")+
      indices.map(i=>'<text text-anchor="middle" x="'+px(i)+'" y="'+(margin.t+h+17)+'">'+ids[i]+'</text>').join("")+
      '<polyline fill="none" stroke="'+c.line+'" stroke-width="2.5" points="'+pts.join(' ')+'"/>'+
      pts.map(([a,b],i)=>i===last?'<path fill="'+c.accent+'" d="M'+a+' '+b+' m-7 0 7 -7 7 7 -7 7Z"/>':
      '<circle fill="'+c.line+'" stroke="white" r="4" cx="'+a+'" cy="'+b+'"><title>RFC '+ids[i]+' · '+fmt(y[i])+' bytes</title></circle>').join("")+'</svg>';
  }
}
let width=window.innerWidth;
window.addEventListener("resize",()=>{
  if(width!==window.innerWidth){width=window.innerWidth;renderHistory()}
});
