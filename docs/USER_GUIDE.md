# ThoxMail user guide

ThoxMail keeps mail, calendar, contacts and tasks in one window on your own computer.

## Accounts

Send / Receive, Add Account. Enter your address; ThoxMail looks up the servers.

- **IMAP and SMTP:** use your password, or an app password where the provider asks for one (Gmail, Yahoo, iCloud, Fastmail).
- **JMAP and Exchange servers:** the same window finds them.
- **Sign in with Microsoft:** ThoxMail opens Microsoft's own page in your browser, where it appears as "THOX.ai Mail Client". A work or school account may need its administrator's approval first. An organisation with a registration of its own can set `THOXMAIL_MS_CLIENT_ID` before starting ThoxMail.
- **Sign in with Google:** not available yet.

## Mail

Read in the pane beside the list. Flag, categorise, archive or move from the ribbon, the row, or
the keyboard. Search takes words and filters: `budget from:ada has:attachment is:unread`. Rules are
under Home. Pictures from the web load only when you say so.

## Calendar, People, Tasks

Switch with the bar on the left edge. Drag over empty time to make an appointment.

## Look

File, Options, General sets the theme (System, Light, Classic Light, Dark), the accent (THOX green
by default) and high contrast.

## Your data

The mailbox is a `.thoxmail` file in ThoxMail's settings folder. ThoxMail opens `.mailcraft` files
too. File, Info, Remove ThoxMail's data from this computer deletes the mailbox and stored sign-ins.

## Agents and scripts

Off unless you start ThoxMail with them. See [mcp.md](mcp.md) and
[control-protocol.md](control-protocol.md).

## Questions

- **Does it update itself?** No. There is no release and no signing key yet.
- **Where do problem reports go?** Help, Report a Problem opens a form on GitHub that you submit yourself.
- **Is it the same as MailCraft?** It is based on MailCraft, with THOX.ai's identity and design. The two install side by side.
