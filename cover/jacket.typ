#set page(width:1024pt,height:1536pt,margin:0pt,background:image("rattle-eats-rust-cover.png",width:100%,height:100%))
#place(top+left,dx:183pt,dy:1365pt,block(width:425pt,height:55pt,fill:rgb("0a2130"),radius:4pt)[
  #align(center+horizon,text(font:"Menlo",size:28pt,fill:rgb("59c5b1"))[chiefscientist.org])
])
#if sys.inputs.at("edition",default:"")=="dudley" {
  place(top+left,dx:37pt,dy:352pt,block(width:950pt,height:43pt)[
    #align(center,text(font:"Avenir Next",weight:"bold",size:21pt,tracking:4pt,fill:rgb("62cdb8"))[DUDLEY EDITION])
  ])
}
