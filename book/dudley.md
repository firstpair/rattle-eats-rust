## 01 opening
Dudley was holding a supermarket receipt up to the window of the café on West 72nd Street.

“I bought three lemons,” he said. “There are two on here.”

“You want to go back and pay for the third?”

“I want to hire the fellow who wrote their software.”

He turned the receipt over. On the back he had written three lines of Rust. He was going to run them through Rattle.

“And when the proof comes back,” he said, “I’ll know whether I owe them a lemon.”

We have a few things to settle before he goes back to the store.
## 01 dialogue
### Dudley changes the extension

“I gave it a Rust file. I didn’t supply a proof. It’s obviously running without proofs.”

“Did you supply the machine instructions?”

“No.”

“Would you conclude it’s running without machine instructions?”

He turned the paper over again. “Somebody made those for me.”

“That’s one possibility with the proofs too. Find the build command.”

He drew two little boxes on the receipt, one for the filename and one for the command. There was a third box by the time he handed it back.

“What’s that one?”

“What I asked it to prove. I’ve just thought of the lemons.”
## 02 opening
The owner of the café had a problem of her own. Two people had ordered tea. Her till said one.

“Wonderful,” said Dudley. “A small data set. I’ll interview both of them.”

One was still there. The other was on the crosstown bus. We had the tickets, though, and by the time the next bus came we wanted a program we could run again.
## 02 dialogue
### One ampersand too many

Dudley covered the leftmost ampersand in `&[&str]` with his thumb.

“Have I given you the strings?”

“No. You’ve written a slice type. What size should the function reserve for it by value?”

He uncovered it and covered the other ampersand.

“Now?”

“You’re trying to put bare strings of varying lengths directly in an array. What would the stride be?”

“Ah. Two addresses?”

“Think of a borrowed view as an address and a length. The outer view measures elements. Each inner view measures bytes.”

He wrote *three* beside the outside arrow and *three, six, three* beside the little ones.

“And what does the loop copy?”

“One of those little views.”

“So if I sell a longer drink I can keep the same stride.”

I told him he could. He ordered a macchiato to consolidate the lesson.
## 03 opening
“I’ve met this problem in Lean,” Dudley said. “There was a snail.”

I asked him what happened to it.

“Nothing happened to the snail. It was the fourth animal that had the problem.”

For a man who couldn’t remember which pocket held his MetroCard, he had an excellent memory for a list with three elements. We opened the Lean book where he’d left a coffee stirrer.
## 03 dialogue
### Seven cups of evidence

“Why would I start with seven? I empty the till every morning.”

“Have you ever taken a lunch break?”

“I took one in 1996.”

“And when you came back?”

“Business had continued in my absence.”

I wrote 7 on the top of the tape. He added a tea and passed it back. I covered the first ticket and asked him to finish the shift with the remaining two.

“Eight,” he said, “then coffee leaves it at eight, then tea makes nine.”

“Use the theorem you proposed. What does it let you start with?”

“Zero. Oh.”

He took the pencil. “Leave the seven out. Put a letter there. And give me the right to choose it again after I see the first ticket.”

That last sentence is an excellent description of what we want from the induction hypothesis.
## 04 opening
Dudley arrived with two copies of the program. On one he had written RUST in heavy pencil. On the other he had written RATTLE and corrected a spelling mistake.

“Run these and see if the compilers agree.”

“Which one has the spelling mistake?”

He put them side by side and looked at them for a long time. “How much do we save if we have one copy?”

“An entire category of arguments.”
## 04 dialogue
### The command in the history

“It went through,” Dudley said.

“What went through?”

“The program.”

He showed me a terminal with no red ink. I asked him to scroll up a line. The command ended in `.dev`.

“I’ve been checking the thing I’m developing. Seems a reasonable use of the word.”

“It is. Would you put that line on a release receipt?”

He opened a fresh terminal and wrote down the working directory, target and command before touching Return.

“Do you always do that?” I asked.

“I used to do it after the fact. It got more difficult as the facts improved.”
## 05 opening
By five o’clock the café had sold one espresso, two espressos and an Espresso. The owner maintained that the capitalization was a mistake. The till maintained a position of strict neutrality.

“Make them all lowercase,” said Dudley.

“Before or after you check the limit?”

“Before breakfast, preferably.”

That question would cost us most of the afternoon.
## 05 dialogue
### Two half-full buckets

I gave him a report with 200 sales of `tea` and 100 of `Tea`.

“Both fit,” he said.

“The owner wants one row.”

“Three hundred. We can’t send that.”

“But we checked each row.”

“We checked the wrong rows.” He took a clean sheet. “I’ll normalize the names, check the counts, then send the rows.”

“What happens when the drink that would overflow first depends on the order of the original tickets?”

He drew an arrow through the sorting step. “Sort at the end. If I want to name the first offender, I have to be there when he offends.”

Then he reconsidered. “Call it the first rejected order. We like these people.”
## 06 opening
The manager slid a small metal counter across the table. Dudley pressed the button until the display read 255.

“If I press it again and get zero, we’ve had a very quiet afternoon.”

“If you can’t press it again, how do you tell the next customer?”

He took out a yellow sticky note and wrote FULL. This was our first implementation of an option type.
## 06 dialogue
### The guarantee with a day off

Dudley read the room clause aloud. “Whenever there’s room I get the next number. Lovely. I’ll save myself a line and take the other clause out.”

“What should I return at 255?”

“Nothing.”

“I’ll return seventeen.”

“You can’t.”

“Point to the words that stop me.”

He went over the one remaining line twice. Finally he put his finger on the arrow.

“This is a dreadful little piece of punctuation. The left side takes the day off and the right side goes to the beach.”

He put the full clause back. “I want it in the contract that you can’t sell seventeen drinks on your day off.”
## 07 opening
The receipt now stretched halfway across the table. Dudley asked the cashier for scissors.

“I propose to test the morning, then the afternoon. If both are right I’m going home.”

“Where’s the cut?”

“Lunch.”

“Whose lunch?”

He looked around the room. Two waiters were eating at the bar. A third was arriving in a bicycle helmet.

“I suppose you want me to try every lunch.”
## 07 dialogue
### An empty morning

He cut the paper flush with the first printed line.

“That leaves nothing on the left,” he said. “Why waste a test?”

“Because the program that always reads the first element would like you to skip that one.”

He made the last cut after the last line.

“Empty afternoon. Same reason?”

“Yes. Now move the cut one ticket to the right.”

“If it’s coffee, my tea count stands still.”

“What got smaller?”

“The rest of the tape.”

“Would a counter of unserved teas do for the termination argument?”

He put the scissors down. “On a day like today? We could serve coffee until Thursday and it wouldn’t budge.”
## 08 opening
“Good news,” said Dudley. “The till is verified.”

“Tell me what that means.”

He reached for the printer. A little red lamp came on.

“I was hoping to give it to you in writing.”
## 08 dialogue
### Signed for by the printer

“The machine made a perfectly good request,” I said.

“Did it get an answer?”

“Suppose it did.”

“Then I’d like to see the paper.”

I opened the lid. A tight little roll of receipts was accumulating inside. The paper had missed the slot by half an inch.

Dudley took out the roll, found the last order, and handed it to the lady waiting at the counter. Then he put a pencil mark beside the output theorem.

“Are you crossing it out?”

“No. I’m marking where I came in.”
