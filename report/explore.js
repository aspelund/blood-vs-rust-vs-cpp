const el = id => document.getElementById(id);
const lang = {blood:"Blood",rust:"Rust",cpp:"C++"};
const phaseNames = {A:"Idiomatic",B:"Matched",C1:"First revision",C2:"Final revision"};
const workloads = {paper:"Article-shaped input with 841,350 hits",held:"Path-like strings and repeated map keys",dna:"Four-letter alphabet and clustered integers",small:"8 KiB and 4,096 hash keys",large:"4 MiB and two million hash keys"};
const metric=el("metric");
for(const m of study.metrics) metric.add(new Option(m,m));
metric.value="All stages";
function fmt(n){ return n===0 ? "0" : Number(n.toPrecision(5)).toLocaleString("en-US",{maximumSignificantDigits:5}); }
function render(){
  const data=el("dataset").value;
  const phase=el("phase").value;
  const ratio=el("scale").value==="ratio";
  const m=metric.value;
  const unit=ratio?"×":study.units[m];
  const rows=study.rows.filter(r=>r[0]===data && r[2]===m && (phase==="*" || phase===r[1].split("/")[0]));
  const results=rows.map(r=>{
    const [p,l]=r[1].split("/");
    const [v,lo,hi]=r.slice(ratio?6:3,ratio?9:6);
    return {p,l,v,lo,hi};
  });
  const max=Math.max(...results.map(r=>r.hi))*1.02;
  const label=ratio?"paired median ratio to Rust in each phase":"absolute median";
  el("status").textContent=workloads[data]+" · "+(data==="paper"?21:11)+" shuffled blocks · "+label+". "+(ratio?"Below 1 means smaller than Rust. ":"")+(m==="IPC"?"Higher IPC alone does not imply less time.":"");
  let chart="",table="";
  for(const [p,name] of Object.entries(phaseNames)){
    const group=results.filter(r=>r.p===p);
    if(!group.length)continue;
    chart+='<div class="group"><strong>'+p+" · "+name+'</strong>';
    for(const {l,v,lo,hi} of group){
      chart+='<div class="bar"><b>'+lang[l]+'</b><span class="track"><i style="--c:var(--'+l+');width:'+100*v/max+'%"></i><u style="left:'+100*lo/max+'%;width:'+100*(hi-lo)/max+'%"></u></span><span>'+fmt(v)+' '+unit+'</span></div>';
      table+='<tr><th scope="row">'+p+' · '+lang[l]+'</th><td>'+fmt(v)+'</td><td>'+fmt(lo)+'</td><td>'+fmt(hi)+'</td></tr>';
    }
    chart+='</div>';
  }
  el("bars").innerHTML=chart;
  el("readout").innerHTML='<caption>'+m+' ('+unit+') · '+label+'</caption><thead><tr><th scope="col">Implementation</th><th scope="col">Median</th><th scope="col">95% lower</th><th scope="col">95% upper</th></tr></thead><tbody>'+table+'</tbody>';
}
for(const s of document.querySelectorAll("select")) s.addEventListener("change",render);
render();
