-- Add migration script here
create table DeviceOwner
(
    ID integer not null primary key,
    Name text
);

create table Device (
    MAC text not null primary key,
    Owner integer,
    foreign key (Owner) references DeviceOwner(ID)
);
