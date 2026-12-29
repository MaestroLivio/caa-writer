// Registro effimero. Nessuna scrittura nella libreria o nel profilo.
const trials=[];
const form=el("observation");
let dirty=false;
let draft=false;
function refreshLog(){
  const blocked=trials.filter(t=>t.outcome==="Bloccato" ||
    ["Attivazione involontaria","Disorientamento","Barriera critica"].includes(t.issue));
  el("counts").textContent="· "+trials.length+" registrate"+(blocked.length?" · STOP su "+blocked.length+(blocked.length===1?" prova":" prove"):"");
  el("download").disabled=!trials.length;
  el("observations").replaceChildren(...trials.map((t,i)=>{
    const row=document.createElement("li");
    row.textContent=[t.title,"pag. "+t.page,t.version,t.outcome,t.issue,t.note].filter(Boolean).join(" · ")+" ";
    const remove=document.createElement("button");
    remove.textContent="Rimuovi";
    remove.setAttribute("aria-label","Rimuovi prova "+(i+1));
    remove.onclick=()=>{
      if(!confirm("Rimuovere questa osservazione dal registro in memoria?"))return;
      trials.splice(i,1);
      dirty=true;
      refreshLog();
      el("notice").textContent="Osservazione rimossa.";
      el("record").focus();
    };
    row.append(remove);
    return row;
  }));
}
form.oninput=()=>{draft=true};
function discardDraft(){
  if(!draft)return true;
  if(!confirm("Cambiare pagina e scartare i dati della prova non registrata?"))return false;
  form.reset();
  draft=false;
  return true;
}
form.onsubmit=e=>{
  e.preventDefault();
  const d=data[index];
  const fields=Object.fromEntries(new FormData(form));
  trials.push({id:d.id,title:d.title,page:page+1,sha256:fields.version==="Prima"?d.original:d.sha256,...fields});
  dirty=true;
  draft=false;
  form.reset();
  refreshLog();
  el("notice").textContent="Prova registrata per "+d.title+" · pagina "+(page+1)+". "+el("counts").textContent;
};
el("download").onclick=()=>{
  const link=document.createElement("a");
  link.href=URL.createObjectURL(new Blob([JSON.stringify({schema:1,trials},null,2)],{type:"application/json"}));
  link.download="CAA-prove-"+Date.now()+".json";
  link.click();
  setTimeout(()=>URL.revokeObjectURL(link.href),30000);
  dirty=false;
  el("notice").textContent="Esportazione richiesta. Verifica il file prima di chiudere.";
};
window.addEventListener("beforeunload",e=>{
  if(dirty||draft){e.preventDefault();e.returnValue=true;}
});
refreshLog();
