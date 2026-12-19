const picker=document.getElementById('picker')
const table=document.getElementById('modes')
const state=[0,0]
const output=document.createElement('output')
output.setAttribute('aria-live','polite')
function update(){
  const [file,build]=state
  const row=table.tBodies[0].rows[build?2:file]
  output.textContent=(build?(file?'Native by default. ':'Rust dialect. '):'')+row.cells[2].textContent
  Array.from(picker.querySelectorAll('div')).forEach((group,i)=>{
    Array.from(group.querySelectorAll('button')).forEach((b,j)=>b.setAttribute('aria-pressed',state[i]===j))
  })
}
for(const [i,[label,...options]] of [['File','.rs','.rt'],['Build','Proved','Unproved']].entries()){
  const group=document.createElement('div')
  group.setAttribute('role','group')
  group.setAttribute('aria-label',label)
  const title=document.createElement('b')
  title.textContent=label
  group.append(title)
  options.forEach((option,j)=>{
    const button=document.createElement('button')
    button.textContent=option
    button.onclick=()=>{state[i]=j;update()}
    group.append(button)
  })
  picker.append(group)
}
picker.append(output)
picker.hidden=false
update()
